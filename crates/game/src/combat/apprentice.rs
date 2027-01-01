//! The Apprentice's skills: Master Stroke and Second Nature (spec 4.6): what each does as it
//! lands and whatever it leaves running after, with its tests. The fight
//! calls in here from its own seams ([`Combat::land_skill`] and
//! [`Combat::lacking`] first of all).
//!
//! Both are about the one kind of weapon its bearer has made their own
//! ([`Fighter::own`]), and neither starts with any other in hand
//! ([`crate::skills::Needs::Own`]).

use super::{
    rules::{Deed, Does, Twist},
    *,
};

/// The heavy a Master Stroke with a steel weapon is: one charged in full,
/// without the charging.
pub const MASTER_HEAVY: Stroke = Stroke::Heavy { charge: 1.0 };
/// What a Master Stroke's arrow or bolt does, against an ordinary one of
/// the same weapon: its damage (and so its blast's), its impact and its
/// knockback.
pub const MASTER_SHOT_DAMAGE: f32 = 2.0;
pub const MASTER_SHOT_IMPACT: f32 = 3.0;
pub const MASTER_SHOT_KNOCKBACK: f32 = 1.5;

/// Seconds that Second Nature lasts.
pub const SECOND_NATURE_TIME: f32 = 8.0;
/// Each attack to land in that while takes this many times as long off the
/// Master Stroke's cooldown as an ordinary attack with the weapon takes,
/// windup and recovery together: a second for a wand, nearly two for a
/// staff. So a quick weapon gains no more by it than a slow one, and the
/// cooldown runs three and a half times as fast as it would and no faster,
/// however quick the hand.
pub const HURRY: f32 = 2.5;
/// Flow State: seconds each hit makes Second Nature last longer, and the
/// most it is made to. With all there is to shorten its wait it is still
/// over before it is ready again (docs/DESIGN.md, 7).
pub const FLOW_ON: f32 = 0.5;
pub const FLOW_MOST: f32 = 3.0;
/// Flow State: how much faster each hit in Second Nature makes the player,
/// and for how many seconds.
pub const FLOW_HASTE: f32 = 0.25;
pub const FLOW_FOR: f32 = 1.5;
/// Echoing Stroke: seconds after a Master Stroke that it lands again, and
/// how hard.
pub const ECHO_AFTER: f32 = 0.35;
pub const ECHO_SHARE: f32 = 0.5;

impl Fighter {
    /// Second Nature takes hold, for [`SECOND_NATURE_TIME`] seconds.
    pub(super) fn begin_second_nature(&mut self) {
        self.nature = SECOND_NATURE_TIME;
        self.knack.flowed = 0.0;
    }

    /// Flow State: an attack has landed while Second Nature is up, which
    /// lasts the longer for it, and the next comes the sooner.
    pub(super) fn flow_on(&mut self, events: &mut Vec<Event>) {
        if self.nature > 0.0 && self.has(Twist::FlowState) {
            let more = FLOW_ON.min(FLOW_MOST - self.knack.flowed);
            self.nature += more;
            self.knack.flowed += more;
            self.quicken(FLOW_HASTE, FLOW_FOR);
            self.tell(Twist::FlowState, None, events);
        }
    }

    /// Second Nature running out, told of as it does.
    pub(super) fn tick_second_nature(&mut self, dt: f32, events: &mut Vec<Event>) {
        if self.nature <= 0.0 {
            return;
        }
        self.nature = (self.nature - dt).max(0.0);
        // What is left of a second in too many small steps is not a tick
        // more.
        if self.nature <= 1e-4 {
            self.nature = 0.0;
            events.push(Event::SkillEnded {
                skill: Skill::SecondNature,
            });
        }
    }

    /// Whether an attack begun now costs nothing: Second Nature is up and
    /// the weapon it is for is in hand. It covers the weapon's own attacks
    /// alone: skills, dodges, blocks and running cost what they always do.
    /// Stamina comes back through a free attack as it does at rest, since
    /// there is no other time in the middle of a rush for it to pay for the
    /// Master Strokes that Second Nature brings round.
    pub fn attacks_are_free(&self) -> bool {
        self.nature > 0.0 && self.own
    }

    /// Whether there is the stamina for an attack that costs `cost`, which
    /// there always is for one that is free.
    pub(super) fn has_stamina_for(&self, cost: f32) -> bool {
        self.attacks_are_free() || self.stamina >= cost
    }

    /// Spends `cost` stamina on an attack, unless it is free: then none
    /// goes, and the wait for it to come back does not start again.
    pub(super) fn spend_on_attack(&mut self, cost: f32) {
        if !self.attacks_are_free() {
            self.spend(cost);
        }
    }

    /// An ordinary attack with the weapon in hand has landed on an enemy:
    /// while Second Nature is up and that weapon is the one it is for, the
    /// Master Stroke is ready sooner by [`HURRY`] times as long as a light
    /// swing, a shot or a cast of the weapon takes.
    pub(super) fn hurry_master_stroke(&mut self) {
        if !self.attacks_are_free() {
            return;
        }
        let hurried = HURRY * (self.weapon.windup + self.weapon.recover) / self.haste();
        for slot in 0..SLOTS {
            if self.skills[slot] == Some(Skill::MasterStroke) {
                self.cooldowns[slot] = (self.cooldowns[slot] - hurried).max(0.0);
                if self.cooldowns[slot] <= 0.0 {
                    self.cooldown_lengths[slot] = 0.0;
                }
            }
        }
    }
}

impl Combat {
    /// The moment a Master Stroke lands, with the player at `from` looking
    /// along `forward`. What it is goes by how the weapon attacks: with a
    /// steel weapon a heavy charged in full ([`MASTER_HEAVY`]), to the worn
    /// enchants and to all it strikes; with a bow one arrow, and with a
    /// staff or a wand one bolt, for no mana, that lands
    /// [`MASTER_SHOT_DAMAGE`] times as hard as an ordinary one.
    pub(super) fn land_master_stroke(
        &mut self,
        grid: &impl TileGrid,
        from: Vec2,
        forward: Vec2,
        events: &mut Vec<Event>,
    ) {
        if self.fighter.has(Twist::EchoingStroke) {
            self.fighter.knack.deeds.push(Deed {
                does: Does::Again,
                at: None,
                dir: forward,
                delay: ECHO_AFTER,
            });
        }
        let weapon = self.fighter.weapon;
        let kind = match weapon.attack {
            Attack::Melee => {
                let half_arc = weapon.half_arc + MASTER_HEAVY.extra_arc();
                let blow = weapon.blow(MASTER_HEAVY, Vec2::ZERO);
                self.sweep(grid, from, forward, half_arc, blow, MASTER_HEAVY, events);
                return;
            }
            Attack::Ranged => ShotKind::Arrow,
            Attack::Magic => ShotKind::Bolt,
        };
        let mut shot = self.shot_along(grid, kind, from, forward);
        shot.damage *= MASTER_SHOT_DAMAGE;
        shot.impact *= MASTER_SHOT_IMPACT;
        shot.knockback *= MASTER_SHOT_KNOCKBACK;
        self.shots.push(shot);
        self.shot_fired(kind, events);
    }

    /// Echoing Stroke: the Master Stroke lands again from where the player
    /// now stands, [`ECHO_SHARE`] as hard. With steel it is no blow of the
    /// weapon's own, so no enchant answers it, and with a bow or a staff it
    /// is a shot like any other. No rule answers either.
    pub(super) fn echo_master_stroke(
        &mut self,
        grid: &impl TileGrid,
        from: Vec2,
        forward: Vec2,
        events: &mut Vec<Event>,
    ) {
        self.fighter.tell(Twist::EchoingStroke, None, events);
        let weapon = self.fighter.weapon;
        let kind = match weapon.attack {
            Attack::Melee => {
                let arc = weapon.half_arc + MASTER_HEAVY.extra_arc();
                let blow = weapon.blow(MASTER_HEAVY, Vec2::ZERO);
                let blow = Blow {
                    damage: blow.damage * ECHO_SHARE,
                    impact: blow.impact * ECHO_SHARE,
                    knockback: 0.0,
                    ..blow
                };
                self.strike_all_before(grid, from, forward, arc, blow, events);
                return;
            }
            Attack::Ranged => ShotKind::Arrow,
            Attack::Magic => ShotKind::Bolt,
        };
        let mut shot = self.shot_along(grid, kind, from, forward);
        shot.damage *= MASTER_SHOT_DAMAGE * ECHO_SHARE;
        shot.impact *= MASTER_SHOT_IMPACT * ECHO_SHARE;
        shot.unbidden = true;
        self.shots.push(shot);
        self.shot_fired(kind, events);
    }

    /// Lands `blow` on everyone a swing would reach ([`Combat::sweep`]), as
    /// [`Combat::strike_and_reap`] does: in the weapon's reach, within `arc`
    /// radians either side of `forward`, or in front of the player and
    /// pressed right against them, and in plain sight of `from`.
    pub(super) fn strike_all_before(
        &mut self,
        grid: &impl TileGrid,
        from: Vec2,
        forward: Vec2,
        arc: f32,
        blow: Blow,
        events: &mut Vec<Event>,
    ) {
        let reach = self.fighter.weapon.reach;
        let forward = forward.try_normalize().unwrap_or(Vec2::NEG_Y);
        // Past a half turn the cosine would come round again.
        let within = arc.min(std::f32::consts::PI).cos() - 1e-4;
        for i in 0..self.enemies.len() {
            let e = &self.enemies[i];
            let offset = e.pos - from;
            let dir = offset.try_normalize().unwrap_or(forward);
            let facing = forward.dot(dir);
            let gap = offset.length() - e.stats.radius;
            let point_blank = gap <= player::RADIUS + 0.1;
            if e.is_alive()
                && gap <= reach
                && (facing >= within || point_blank && facing >= 0.0)
                && line_of_sight(grid, from, e.pos)
            {
                self.strike_and_reap(grid, i, Blow { dir, ..blow }, events);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        combat::rules::{self, tests::told},
        grid::AsciiGrid,
    };

    const DT: f32 = 1.0 / 60.0;
    const NORTH: Vec2 = Vec2::NEG_Y;
    /// The middle of the [`hall`].
    const HERE: Vec2 = Vec2::new(6.5, 6.5);
    /// The two skills on their keys.
    const KNOWN: [Option<Skill>; SLOTS] = [Some(Skill::MasterStroke), Some(Skill::SecondNature)];
    /// Every kind an Apprentice may make their own.
    const KINDS: [WeaponKind; 6] = [
        WeaponKind::Sword,
        WeaponKind::Axe,
        WeaponKind::Mace,
        WeaponKind::Bow,
        WeaponKind::Staff,
        WeaponKind::Wand,
    ];

    /// An open hall, eleven tiles each way inside its walls.
    fn hall() -> AsciiGrid {
        let wall = "#############";
        let mut rows = vec![wall];
        rows.extend(["#...........#"; 11]);
        rows.push(wall);
        AsciiGrid::new(&rows)
    }

    /// An Apprentice who knows both skills with their own `kind` in hand,
    /// and no one else about.
    fn apprentice(kind: WeaponKind) -> Combat {
        let mut c = Combat::new();
        c.fighter.weapon = Weapon::of(kind, 10.0);
        c.fighter.own = true;
        c.fighter.learn(KNOWN);
        c
    }

    /// A skeleton `ahead` tiles north that stays where it is, does nothing
    /// and cannot be killed in a test.
    fn dummy(c: &mut Combat, ahead: f32) {
        let mut e = Enemy::new(EnemyKind::Skeleton, false, 1, HERE + NORTH * ahead);
        e.health = 1e6;
        e.stats.max_health = 1e6;
        e.stats.poise = 1e6;
        e.poise = 1e6;
        e.stats.speed = 0.0;
        c.enemies.push(e);
    }

    fn press(slot: usize) -> Controls {
        Controls {
            skill: Some(slot),
            ..Controls::default()
        }
    }

    fn attack() -> Controls {
        Controls {
            attack_pressed: true,
            attack_held: true,
            ..Controls::default()
        }
    }

    /// One tick with `controls`, everyone kept where they stand and off the
    /// player.
    fn tick(c: &mut Combat, controls: Controls) -> Vec<Event> {
        let mut events = Vec::new();
        let mut pos = HERE;
        let stood: Vec<Vec2> = c.enemies.iter().map(|e| e.pos).collect();
        c.tick(&hall(), &mut pos, NORTH, controls, DT, &mut events);
        for (e, at) in c.enemies.iter_mut().zip(stood) {
            e.pos = at;
            e.knock = Vec2::ZERO;
            e.mind = Mind::Chasing;
        }
        c.fighter.health = c.fighter.max_health;
        events
    }

    fn wait(c: &mut Combat, seconds: f32) -> Vec<Event> {
        (0..(seconds / DT).round() as u32)
            .flat_map(|_| tick(c, Controls::default()))
            .collect()
    }

    /// Ticks with nothing pressed until the weapon is free and nothing is
    /// in flight.
    fn settle(c: &mut Combat) -> Vec<Event> {
        let mut events = Vec::new();
        for _ in 0..600 {
            if c.fighter.swing == Swing::Ready && c.shots.is_empty() {
                return events;
            }
            events.extend(tick(c, Controls::default()));
        }
        panic!("it never ended: {events:?}");
    }

    /// One ordinary attack, clicked, to its end.
    fn strike_once(c: &mut Combat) -> Vec<Event> {
        let mut events = tick(c, Controls::tap(true));
        events.extend(settle(c));
        events
    }

    fn count(events: &[Event], f: impl Fn(&Event) -> bool) -> usize {
        events.iter().filter(|e| f(e)).count()
    }

    fn ended(events: &[Event]) -> usize {
        let skill = Skill::SecondNature;
        count(events, |e| *e == Event::SkillEnded { skill })
    }

    /// What one ordinary hit of the weapon hurries the Master Stroke by.
    fn hurry_of(c: &Combat) -> f32 {
        let w = c.fighter.weapon;
        HURRY * (w.windup + w.recover)
    }

    #[test]
    fn with_steel_it_is_a_heavy_charged_in_full_and_not_charged_for() {
        for kind in [WeaponKind::Sword, WeaponKind::Axe, WeaponKind::Mace] {
            let mut c = apprentice(kind);
            dummy(&mut c, 0.9);
            let before = c.enemies[0].clone();
            let mut events = tick(&mut c, press(0));
            events.extend(settle(&mut c));
            let weapon = c.fighter.weapon;
            let damage = weapon.damage * Stroke::Heavy { charge: 1.0 }.damage();
            assert!((damage - weapon.damage * 2.2).abs() < 1e-3);
            let hit = Event::SwingHit {
                damage,
                stroke: Stroke::Heavy { charge: 1.0 },
            };
            assert_eq!(count(&events, |e| *e == hit), 1, "{kind:?}: {events:?}");
            let dealt = before.health - c.enemies[0].health;
            assert!((dealt - damage).abs() < 0.2, "{kind:?}: {dealt}");
            let worn = before.poise - c.enemies[0].poise;
            assert!((worn - weapon.impact * 3.0).abs() < 0.2, "{kind:?}: {worn}");
        }
        // To the worn enchants it is the heavy it is.
        let mut c = apprentice(WeaponKind::Sword);
        dummy(&mut c, 0.9);
        c.enemies[0].health = 1.0;
        c.fighter.gear.plunder = 0.5;
        let mut events = Vec::new();
        c.land_master_stroke(&hall(), HERE, NORTH, &mut events);
        let enchant = Enchant::Plunder;
        assert_eq!(count(&events, |e| *e == Event::Proc { enchant }), 1);
    }

    #[test]
    fn it_lands_long_before_a_heavy_could_have_been_charged() {
        for kind in KINDS {
            let mut c = apprentice(kind);
            tick(&mut c, press(0));
            let (windup, recover) = c.fighter.swing_times();
            let def = Skill::MasterStroke.def();
            assert_eq!(windup, def.windup.seconds(c.fighter.weapon.windup));
            assert_eq!(recover, def.recover.seconds(c.fighter.weapon.recover));
            assert!(windup < c.fighter.weapon.windup, "{kind:?}");
            assert!(windup < CHARGE_FULL / 3.0, "{kind:?}: {windup}");
        }
    }

    #[test]
    fn with_a_bow_or_a_staff_it_is_one_shot_that_lands_twice_as_hard() {
        for (kind, flies) in [
            (WeaponKind::Bow, ShotKind::Arrow),
            (WeaponKind::Staff, ShotKind::Bolt),
            (WeaponKind::Wand, ShotKind::Bolt),
        ] {
            let mut c = apprentice(kind);
            c.fighter.mana = 0.0;
            c.fighter.mana_regen = 0.0;
            let plain = c.shot_along(&hall(), flies, HERE, NORTH);
            let mut events = tick(&mut c, press(0));
            while c.shots.is_empty() {
                events.extend(tick(&mut c, Controls::default()));
                assert!(events.len() < 50, "{kind:?} never loosed");
            }
            assert_eq!(
                count(&events, |e| *e == Event::ShotFired { kind: flies }),
                1
            );
            assert_eq!(c.shots.len(), 1, "{kind:?}");
            let shot = c.shots[0];
            assert_eq!(shot.kind, flies);
            assert_eq!(shot.damage, plain.damage * 2.0);
            assert_eq!(shot.impact, plain.impact * MASTER_SHOT_IMPACT);
            assert_eq!(shot.knockback, plain.knockback * MASTER_SHOT_KNOCKBACK);
            assert_eq!((shot.splash, shot.speed), (plain.splash, plain.speed));
            assert_eq!(shot.pierce, 0, "it stops in the first it strikes");
            // It asked for no mana, and there was none.
            assert_eq!(count(&events, |e| *e == Event::OutOfMana), 0);
            assert_eq!(c.fighter.mana, 0.0);
        }
    }

    #[test]
    fn a_staff_s_master_stroke_bursts_as_hard_as_it_strikes() {
        let mut c = apprentice(WeaponKind::Staff);
        dummy(&mut c, 3.0);
        dummy(&mut c, 3.0);
        c.enemies[1].pos.x += 0.9;
        assert!(c.fighter.weapon.splash > 0.6);
        tick(&mut c, press(0));
        settle(&mut c);
        let lost = |i: usize| 1e6 - c.enemies[i].health;
        assert!((lost(0) - 20.0).abs() < 0.2, "{}", lost(0));
        assert!((lost(1) - 20.0 * SPLASH_SHARE).abs() < 0.2, "{}", lost(1));
    }

    #[test]
    fn both_are_refused_with_any_weapon_but_one_s_own() {
        for skill in [Skill::MasterStroke, Skill::SecondNature] {
            let slot = skill.def().slot;
            let mut c = apprentice(WeaponKind::Bow);
            c.fighter.own = false;
            let events = tick(&mut c, press(slot));
            let why = Refusal::Weapon;
            assert_eq!(events, [Event::SkillRefused { skill, why }]);
            assert_eq!(c.fighter.cooldowns, [0.0; SLOTS]);
            assert_eq!(c.fighter.stamina, c.fighter.max_stamina);
            assert_eq!(
                why.message(skill),
                format!("{} needs your own weapon", skill.def().name)
            );
            // Put away while it winds up, it comes to nothing.
            c.fighter.own = true;
            tick(&mut c, press(slot));
            c.fighter.own = false;
            let events = settle(&mut c);
            assert_eq!(
                count(&events, |e| matches!(e, Event::SkillLanded { .. })),
                0
            );
            assert_eq!((c.shots.len(), c.fighter.nature), (0, 0.0));
        }
    }

    #[test]
    fn second_nature_lasts_eight_seconds_and_says_when_it_is_over() {
        let mut c = apprentice(WeaponKind::Sword);
        let mut events = tick(&mut c, press(1));
        assert_eq!(c.fighter.nature, 0.0, "not before it lands");
        while c.fighter.nature <= 0.0 {
            events.extend(tick(&mut c, Controls::default()));
            assert!(events.len() < 50);
        }
        assert_eq!(c.fighter.nature, SECOND_NATURE_TIME);
        let events = wait(&mut c, SECOND_NATURE_TIME - 0.05);
        assert_eq!(ended(&events), 0);
        assert!(c.fighter.attacks_are_free());
        assert_eq!(ended(&wait(&mut c, 0.1)), 1);
        assert_eq!(c.fighter.nature, 0.0);
        assert!(!c.fighter.attacks_are_free());
        // And says it once.
        assert_eq!(ended(&wait(&mut c, 1.0)), 0);
    }

    #[test]
    fn during_second_nature_every_attack_of_one_s_own_weapon_is_free() {
        for kind in KINDS {
            let mut c = apprentice(kind);
            c.fighter.stamina = 0.0;
            c.fighter.mana = 0.0;
            c.fighter.stamina_regen = 0.0;
            c.fighter.mana_regen = 0.0;
            c.fighter.begin_second_nature();
            // Held down, the button makes one attack after another, or a
            // heavy with steel: on nothing at all.
            let mut events = Vec::new();
            for _ in 0..(3.0 / DT) as u32 {
                events.extend(tick(&mut c, attack()));
            }
            let begun = count(&events, |e| *e == Event::SwingStarted);
            assert!(begun >= 2, "{kind:?}: {begun}");
            let short = |e: &Event| matches!(e, Event::OutOfStamina | Event::OutOfMana);
            assert_eq!(count(&events, short), 0, "{kind:?}");
            assert_eq!((c.fighter.stamina, c.fighter.mana), (0.0, 0.0));
            assert!(!c.fighter.winded, "{kind:?}: a free arrow is drawn in full");
            if c.fighter.is_melee() {
                let heavy = |e: &Event| matches!(e, Event::HeavySwing { .. });
                assert!(count(&events, heavy) >= 1, "{kind:?}");
            }
        }
        // The chain has its finisher on an empty bar too, and a full bar
        // stays full through it.
        for stamina in [0.0, MAX_STAMINA] {
            let mut c = apprentice(WeaponKind::Sword);
            c.fighter.stamina = stamina;
            c.fighter.stamina_regen = 0.0;
            c.fighter.begin_second_nature();
            let events: Vec<Event> = (0..3).flat_map(|_| strike_once(&mut c)).collect();
            assert_eq!(count(&events, |e| *e == Event::Finisher), 1);
            assert_eq!(c.fighter.stamina, stamina);
        }
    }

    #[test]
    fn stamina_comes_back_through_a_free_attack_and_no_other() {
        for kind in [WeaponKind::Mace, WeaponKind::Bow] {
            for free in [true, false] {
                let mut c = apprentice(kind);
                c.fighter.stamina = 20.0;
                if free {
                    c.fighter.begin_second_nature();
                }
                for _ in 0..(2.0 / DT) as u32 {
                    let ready = c.fighter.swing == Swing::Ready;
                    tick(&mut c, Controls::tap(ready));
                }
                let grown = c.fighter.stamina > 20.0 + STAMINA_REGEN;
                assert_eq!(grown, free, "{kind:?}: {}", c.fighter.stamina);
                assert!(free || c.fighter.stamina < 20.0, "{kind:?}");
            }
        }
    }

    #[test]
    fn nothing_else_is_free_during_second_nature() {
        // The Master Stroke itself, and a dodge.
        let mut c = apprentice(WeaponKind::Sword);
        c.fighter.stamina_regen = 0.0;
        c.fighter.begin_second_nature();
        let Cost::Stamina(cost) = Skill::MasterStroke.def().cost else {
            panic!("a Master Stroke costs stamina");
        };
        tick(&mut c, press(0));
        assert_eq!(c.fighter.stamina, MAX_STAMINA - cost);
        settle(&mut c);
        let before = c.fighter.stamina;
        let dodge = Controls {
            dodge: true,
            ..Controls::default()
        };
        tick(&mut c, dodge);
        assert_eq!(c.fighter.stamina, before - DODGE_COST);
        // Any other weapon: it costs what it did, and the window runs on.
        let mut c = apprentice(WeaponKind::Sword);
        c.fighter.begin_second_nature();
        c.fighter.own = false;
        tick(&mut c, Controls::tap(true));
        assert_eq!(c.fighter.stamina, MAX_STAMINA - LIGHT_COST);
        c.fighter.weapon = Weapon::of(WeaponKind::Wand, 5.0);
        settle(&mut c);
        c.fighter.mana = 0.0;
        c.fighter.mana_regen = 0.0;
        assert_eq!(tick(&mut c, Controls::tap(true)), [Event::OutOfMana]);
        assert!(c.fighter.nature > 0.0);
        // One's own again, and it is free again.
        settle(&mut c);
        c.fighter.own = true;
        assert_eq!(tick(&mut c, Controls::tap(true)), [Event::SwingStarted]);
        // Without Second Nature nothing is.
        let mut c = apprentice(WeaponKind::Bow);
        tick(&mut c, Controls::tap(true));
        assert_eq!(c.fighter.stamina, MAX_STAMINA - ARROW_COST);
    }

    #[test]
    fn each_attack_that_lands_hurries_the_master_stroke_once() {
        for kind in KINDS {
            // Two enemies in reach, or in the blast: still one count.
            let mut c = apprentice(kind);
            let ahead = if c.fighter.is_melee() { 0.9 } else { 2.0 };
            dummy(&mut c, ahead);
            dummy(&mut c, ahead);
            c.enemies[1].pos.x += 0.3;
            let left = |c: &Combat| c.fighter.cooldowns[0];
            // What a second of nothing, a landed attack without Second
            // Nature, and one with it, take off the same wait.
            let spent = |c: &mut Combat, own: bool| {
                c.fighter.own = own;
                c.fighter.cooldowns[0] = 8.0;
                c.fighter.cooldown_lengths[0] = 8.0;
                let mut ticks = 1;
                let mut events = tick(c, Controls::tap(true));
                while c.fighter.swing != Swing::Ready || !c.shots.is_empty() {
                    events.extend(tick(c, Controls::default()));
                    ticks += 1;
                }
                let landed =
                    |e: &Event| matches!(e, Event::SwingHit { .. } | Event::ShotHit { .. });
                assert_eq!(count(&events, landed), 1, "{kind:?}: {events:?}");
                8.0 - left(c) - ticks as f32 * DT
            };
            assert!(spent(&mut c, true).abs() < 1e-3, "{kind:?} without it");
            c.fighter.nature = 100.0;
            let hurried = spent(&mut c, true);
            assert!((hurried - hurry_of(&c)).abs() < 1e-3, "{kind:?}: {hurried}");
            assert!((0.95..=1.9).contains(&hurried), "{kind:?}: {hurried}");
            // Nothing for another weapon.
            assert!(spent(&mut c, false).abs() < 1e-3, "{kind:?} not one's own");
        }
    }

    #[test]
    fn neither_a_miss_nor_the_master_stroke_itself_hurries_it() {
        for kind in KINDS {
            // At the air.
            let mut c = apprentice(kind);
            c.fighter.nature = 100.0;
            c.fighter.cooldowns[0] = 8.0;
            c.fighter.cooldown_lengths[0] = 8.0;
            let mut ticks = 1;
            tick(&mut c, Controls::tap(true));
            while c.fighter.swing != Swing::Ready || !c.shots.is_empty() {
                tick(&mut c, Controls::default());
                ticks += 1;
            }
            let wanted = 8.0 - ticks as f32 * DT;
            assert!((c.fighter.cooldowns[0] - wanted).abs() < 1e-3, "{kind:?}");
            // A Master Stroke that lands.
            let mut c = apprentice(kind);
            c.fighter.nature = 100.0;
            let ahead = if c.fighter.is_melee() { 0.9 } else { 2.0 };
            dummy(&mut c, ahead);
            tick(&mut c, press(0));
            let mut ticks = 0;
            while c.fighter.swing != Swing::Ready || !c.shots.is_empty() {
                tick(&mut c, Controls::default());
                ticks += 1;
            }
            assert!(c.enemies[0].health < 1e6, "{kind:?} landed");
            let wanted = Skill::MasterStroke.def().cooldown - ticks as f32 * DT;
            assert!((c.fighter.cooldowns[0] - wanted).abs() < 1e-3, "{kind:?}");
        }
    }

    #[test]
    fn a_cooldown_hurried_to_its_end_is_ready_and_no_other_is_hurried() {
        let mut c = apprentice(WeaponKind::Mace);
        c.fighter.nature = 100.0;
        dummy(&mut c, 0.9);
        c.fighter.cooldowns = [0.9, 9.0];
        c.fighter.cooldown_lengths = [8.0, 22.0];
        c.fighter.hurry_master_stroke();
        assert_eq!(c.fighter.cooldowns, [0.0, 9.0]);
        assert_eq!(c.fighter.cooldown_lengths, [0.0, 22.0]);
        assert_eq!(c.fighter.cooldown_progress(0), 1.0);
    }

    /// Attacks for as long as Second Nature lasts, using the Master Stroke
    /// whenever it will go, and returns how many went and the damage done.
    fn window(kind: WeaponKind, nature: bool, prepare: impl Fn(&mut Fighter)) -> (usize, f32) {
        let mut c = apprentice(kind);
        prepare(&mut c.fighter);
        let ahead = if c.fighter.is_melee() { 0.9 } else { 1.5 };
        dummy(&mut c, ahead);
        if nature {
            tick(&mut c, press(1));
            while c.fighter.nature <= 0.0 {
                tick(&mut c, Controls::default());
            }
        }
        let mut strokes = 0;
        for _ in 0..(SECOND_NATURE_TIME / DT) as u32 {
            // Pressed as the weapon comes free.
            let ready = c.fighter.skill_refusal(0).is_none();
            let controls = if ready && c.fighter.swing == Swing::Ready {
                press(0)
            } else {
                Controls::tap(c.fighter.swing == Swing::Ready)
            };
            let skill = Skill::MasterStroke;
            let events = tick(&mut c, controls);
            strokes += count(&events, |e| *e == Event::SkillStarted { skill });
        }
        (strokes, 1e6 - c.enemies[0].health)
    }

    #[test]
    fn in_the_window_the_master_stroke_comes_round_three_or_four_times() {
        for kind in KINDS {
            let (strokes, damage) = window(kind, true, |_| {});
            assert!((3..=4).contains(&strokes), "{kind:?}: {strokes}");
            // It is worth its price to a rested arm, and worth more to a
            // tired one.
            let (_, plain) = window(kind, false, |_| {});
            assert!(damage > plain * 1.05, "{kind:?}: {damage} against {plain}");
            let (_, tired) = window(kind, true, |f| f.stamina = 40.0);
            let (_, spent) = window(kind, false, |f| f.stamina = 40.0);
            assert!(tired > spent * 1.05, "{kind:?}: {tired} against {spent}");
        }
    }

    #[test]
    fn no_haste_brings_the_master_stroke_round_without_end() {
        // The quickest there is: a well-practised hand, every hit of
        // Flurry's count, and a wise head.
        for kind in KINDS {
            let (strokes, _) = window(kind, true, |f| {
                f.weapon.windup /= 1.3;
                f.weapon.recover /= 1.3;
                f.gear.flurry = 0.04;
                f.cooldown_scale = 0.75;
                f.max_stamina = 500.0;
                f.stamina = 500.0;
            });
            assert!((3..=4).contains(&strokes), "{kind:?}: {strokes}");
        }
    }

    /// An Apprentice with the perks `keys` and their own sword, a dummy of
    /// 1000 health in reach, and the enemies' blows out of it.
    fn schooled(keys: &[&str], kind: WeaponKind) -> Combat {
        let mut c = rules::tests::fight(keys, kind);
        c.fighter.own = true;
        c.fighter.learn(KNOWN);
        (c.fighter.stamina_regen, c.fighter.mana_regen) = (0.0, 0.0);
        let at = HERE + NORTH * 0.9;
        c.enemies.push(rules::tests::foe(EnemyKind::Skeleton, at));
        c
    }

    /// A Master Stroke landing now, and what follows of it.
    fn stroke(c: &mut Combat) -> Vec<Event> {
        let mut events = Vec::new();
        let mut pos = HERE;
        let none = Controls::default();
        let skill = Skill::MasterStroke;
        c.land_skill(&hall(), skill, &mut pos, NORTH, none, &mut events);
        events.extend(rules::tests::go(c, none, 0.8));
        events
    }

    fn lost(c: &Combat) -> f32 {
        1000.0 - c.enemies[0].health
    }

    #[test]
    fn by_rote_the_fourth_hit_in_a_row_is_the_harder_one() {
        let hits = |keys: &[&str]| {
            let mut c = schooled(keys, WeaponKind::Mace);
            let mut had = 0.0;
            [(); 5].map(|()| {
                c.fighter.stamina = c.fighter.max_stamina;
                c.enemies[0].pos = HERE + NORTH * 0.9;
                rules::tests::go(&mut c, Controls::tap(true), 1.2);
                let took = lost(&c) - had;
                had = lost(&c);
                took
            })
        };
        // Against the same stroke of the chain without it.
        for (n, (hit, plain)) in hits(&["by-rote"]).iter().zip(hits(&[])).enumerate() {
            let share = if n == 3 { 1.4 } else { 1.0 };
            assert!(plain > 0.0, "hit {n} never landed");
            assert!(
                (hit / plain - share).abs() < 1e-3,
                "hit {n}: {hit}, {plain}"
            );
        }
    }

    #[test]
    fn a_kill_with_their_own_weapon_pays_and_one_with_another_does_not() {
        for (own, more) in [(true, 8.0), (false, 0.0)] {
            let mut c = schooled(&["long-hours"], WeaponKind::Sword);
            c.fighter.own = own;
            c.enemies[0].health = 1.0;
            (c.fighter.stamina, c.fighter.mana) = (50.0, 50.0);
            let mut events = Vec::new();
            c.land_master_stroke(&hall(), HERE, NORTH, &mut events);
            assert!(!c.enemies[0].is_alive());
            assert_eq!(c.fighter.stamina, 50.0 + more);
            assert_eq!(c.fighter.mana, 50.0 + more);
        }
    }

    #[test]
    fn a_masterpiece_is_soon_ready_again_if_it_kills() {
        for (health, wait) in [(1.0, 2.0), (1000.0, 9.0)] {
            let mut c = schooled(&["masterpiece"], WeaponKind::Sword);
            c.enemies[0].health = health;
            (c.fighter.cooldowns[0], c.fighter.cooldown_lengths[0]) = (9.0, 9.0);
            stroke(&mut c);
            let left = c.fighter.cooldowns[0];
            assert!((left - (wait - 0.8)).abs() < 0.05, "{left}");
        }
    }

    #[test]
    fn a_master_stroke_answers_the_staggered_and_the_whole() {
        // Measured Blow: its stamina back and half as hard again, from the
        // staggered alone.
        let mut hard = Vec::new();
        for staggered in [true, false] {
            let mut c = schooled(&["measured-blow"], WeaponKind::Sword);
            c.fighter.stamina = 50.0;
            if staggered {
                c.enemies[0].mind = Mind::Staggered {
                    t: 0.0,
                    length: 60.0,
                };
            }
            stroke(&mut c);
            let given = if staggered { 15.0 } else { 0.0 };
            assert_eq!(c.fighter.stamina, 50.0 + given);
            hard.push(lost(&c));
        }
        // Opening Move: off its feet, and half as hard again, if nothing had
        // hurt it yet.
        for whole in [true, false] {
            let mut c = schooled(&["opening-move"], WeaponKind::Sword);
            c.enemies[0].health -= if whole { 0.0 } else { 100.0 };
            let events = stroke(&mut c);
            assert_eq!(told(&events, "opening-move"), usize::from(whole));
            hard.push(lost(&c) - if whole { 0.0 } else { 100.0 });
        }
        // The staggered take more from any blow.
        let plain = hard[1];
        assert!((hard[2] / plain - 1.5).abs() < 0.01, "{hard:?}");
        assert!((hard[3] / plain - 1.0).abs() < 0.01, "{hard:?}");
        assert!(hard[0] / plain > 1.5, "{hard:?}");
    }

    #[test]
    fn a_skill_quickens_and_going_unhurt_strengthens() {
        let mut c = schooled(&["muscle-memory"], WeaponKind::Sword);
        rules::tests::go(&mut c, press(0), 0.1);
        assert_eq!(c.fighter.knack.quick, 0.25);
        let dealt = |unhurt: f32| {
            let mut c = schooled(&["unbroken"], WeaponKind::Sword);
            c.fighter.knack.unhurt = unhurt;
            rules::tests::go(&mut c, Controls::tap(true), 0.6);
            lost(&c)
        };
        assert!((dealt(6.0) / dealt(0.0) - 1.2).abs() < 1e-3);
    }

    #[test]
    fn an_echoing_stroke_lands_again_half_as_hard() {
        for kind in [WeaponKind::Sword, WeaponKind::Bow, WeaponKind::Staff] {
            let dealt = |keys: &[&str]| {
                let mut c = schooled(keys, kind);
                let events = stroke(&mut c);
                (lost(&c), told(&events, "echoing-stroke").min(1))
            };
            let (once, twice) = (dealt(&[]), dealt(&["echoing-stroke"]));
            assert_eq!((once.1, twice.1), (0, 1), "{kind:?}");
            let share = twice.0 / once.0;
            assert!((share - 1.0 - ECHO_SHARE).abs() < 0.01, "{kind:?}: {share}");
        }
    }

    #[test]
    fn a_wide_lesson_reaches_those_round_the_one_struck() {
        let aside = |keys: &[&str]| {
            let mut c = schooled(keys, WeaponKind::Bow);
            c.enemies[0].pos = HERE + NORTH * 3.0;
            let at = HERE + NORTH * 3.0 + Vec2::X * 1.2;
            c.enemies.push(rules::tests::foe(EnemyKind::Skeleton, at));
            stroke(&mut c);
            1000.0 - c.enemies[1].health
        };
        assert_eq!(aside(&[]), 0.0);
        assert!(aside(&["wide-lesson"]) > 0.0);
    }

    #[test]
    fn hits_carry_second_nature_on_and_only_so_far() {
        let mut c = schooled(&["flow-state"], WeaponKind::Sword);
        let mut events = Vec::new();
        c.fighter.flow_on(&mut events);
        assert_eq!(c.fighter.nature, 0.0, "nothing to carry on");
        c.fighter.begin_second_nature();
        rules::tests::go(&mut c, Controls::tap(true), 0.5);
        let left = SECOND_NATURE_TIME + FLOW_ON - 0.5;
        assert!((c.fighter.nature - left).abs() < 0.05);
        for _ in 0..20 {
            c.fighter.flow_on(&mut events);
        }
        assert!((c.fighter.nature - left - FLOW_MOST + FLOW_ON).abs() < 0.05);
    }

    #[test]
    fn a_perfected_stroke_marks_whom_it_strikes() {
        let mut c = schooled(&["perfected"], WeaponKind::Sword);
        let events = stroke(&mut c);
        assert_eq!(told(&events, "perfected"), 1);
        assert!(c.enemies[0].is_marked());
        // One mark, of however many it struck.
        let mut c = schooled(&["perfected"], WeaponKind::Sword);
        let beside = c.enemies[0].pos + Vec2::X * 0.4;
        c.enemies
            .push(rules::tests::foe(EnemyKind::Skeleton, beside));
        stroke(&mut c);
        assert!(c.enemies.iter().all(|e| e.health < 1000.0));
        assert_eq!(c.enemies.iter().filter(|e| e.is_marked()).count(), 1);
        // And the death of whoever has a quarter of their health or less.
        for (health, dies) in [(240.0, true), (400.0, false)] {
            let mut c = schooled(&["perfected"], WeaponKind::Sword);
            c.enemies[0].health = health;
            stroke(&mut c);
            let up = c.enemies.iter().any(|e| e.is_alive());
            assert_eq!(!up, dies, "{health}");
        }
    }

    #[test]
    fn an_echo_that_flies_wide_or_strikes_is_no_attack_of_theirs() {
        let mut c = schooled(&["flow-state", "by-rote"], WeaponKind::Bow);
        c.fighter.begin_second_nature();
        c.fighter.knack.streak = 2;
        c.fighter.knack.streak_left = 4.0;
        for way in [NORTH, -NORTH] {
            let mut shot = c.shot_along(&hall(), ShotKind::Arrow, HERE, way);
            shot.unbidden = true;
            c.shots.push(shot);
        }
        let events = rules::tests::go(&mut c, Controls::default(), 1.0);
        assert!(lost(&c) > 0.0);
        assert_eq!(told(&events, "flow-state"), 0);
        assert_eq!(c.fighter.knack.streak, 2);
    }

    #[test]
    fn hard_knocks_do_not_hurry_a_skill_just_begun() {
        let mut c = schooled(&["hard-knocks"], WeaponKind::Sword);
        c.fighter.cooldowns = [10.0; 2];
        c.fighter.cooldown_lengths = [10.0; 2];
        let mut events = Vec::new();
        c.fighter.acting = Some(Skill::SecondNature);
        c.fighter.receive(5.0, NORTH, NORTH, &mut events);
        assert_eq!(c.fighter.cooldowns[0], 10.0);
        c.fighter.acting = None;
        c.fighter.receive(5.0, NORTH, NORTH, &mut events);
        assert_eq!(c.fighter.cooldowns[0], 9.0);
    }
}
