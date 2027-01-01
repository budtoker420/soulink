//! What lasts on an enemy after the blow that brought it (spec 4.3): so far
//! the Rogue's poison, and the Bleeding that some passives leave
//! ([`crate::combat::rules`]).
//!
//! A [`Lasting`] effect has a row of numbers ([`Lasting::def`]), and every
//! enemy carries [`Ails`], room for one [`Ail`] of each. A dose starts it or
//! makes it longer and stronger; time runs it down, and every so often it
//! takes its toll in health ([`tick`]). It is no blow: it does not shove,
//! stagger or wake anyone, nor hurt the more for a stagger. What it kills
//! the player has killed. To add another: its variant in [`Lasting`] and in
//! [`Lasting::ALL`], its row, and whatever gives a dose of it.
//!
//! A trap's gas ([`crate::traps::Cloud`]) is this same poison, and the one
//! thing that gives it to the player and those on their side.
//!
//! The poison itself is on the blades of whoever's passive it is
//! ([`crate::traits::POISONED_WEAPON`]): [`venom`] says how strong a dose
//! their weapon gives, and each hit with it gives one.

use engine::glam::Vec2;

use crate::{
    classes::Class,
    combat::{Enemy, Event, Fighter, Told, When, line_of_sight, rules::Twist},
    derived,
    enchants::{CONTAGION_RADIUS, Enchant},
    grid::TileGrid,
    items::Character,
    relics::Relic,
    traits,
    weapons::WeaponKind,
};

/// Something that stays on an enemy and wears it down.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Lasting {
    Poison,
    /// A wound of steel that will not close.
    Bleed,
}

/// How a [`Lasting`] effect builds up and runs.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LastingDef {
    /// Seconds the first dose lasts.
    pub first: f32,
    /// Seconds each dose after it adds to what is left.
    pub more: f32,
    /// The longest it ever has left, in seconds.
    pub longest: f32,
    /// How many doses it grows by: what comes after them only keeps it
    /// going.
    pub doses: f32,
    /// Seconds from one toll to the next.
    pub every: f32,
}

impl Lasting {
    pub const ALL: [Lasting; 2] = [Lasting::Poison, Lasting::Bleed];

    pub const fn def(self) -> &'static LastingDef {
        match self {
            Self::Poison => &LastingDef {
                first: 3.0,
                more: 1.0,
                longest: 7.0,
                doses: 5.0,
                every: 0.5,
            },
            Self::Bleed => &LastingDef {
                first: 5.0,
                more: 5.0,
                longest: 5.0,
                doses: 3.0,
                every: 0.5,
            },
        }
    }
}

/// One effect at work on one enemy.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Ail {
    /// Health it takes each second.
    pub strength: f32,
    /// How strong it is against the strongest it can be made, 0 to 1: for
    /// the look and the sound of it.
    pub share: f32,
    /// Seconds it has left.
    pub left: f32,
    /// Seconds until it next takes its toll.
    next: f32,
}

impl Ail {
    /// The health it has still to take, left to run out.
    pub fn owed(&self) -> f32 {
        self.strength * self.left.max(0.0)
    }
}

/// Everything at work on one body: room for one of each [`Lasting`].
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Ails([Option<Ail>; Lasting::ALL.len()]);

impl Ails {
    /// What of `what` is on it, if any.
    pub fn get(&self, what: Lasting) -> Option<Ail> {
        self.0[what as usize]
    }

    /// Takes `what` off it, all at once, and says what there was of it.
    pub fn take(&mut self, what: Lasting) -> Option<Ail> {
        self.0[what as usize].take()
    }

    /// Gives one more dose, growing by as many as the row says.
    pub fn dose(&mut self, what: Lasting, strength: f32) {
        self.dose_to(what, strength, what.def().doses);
    }

    /// Gives one more dose of `what`, worth `strength` health a second. It
    /// adds to what is there, in time up to the row's limit and in strength
    /// up to `doses` of them; a weak dose never thins a strong one. Nothing
    /// comes of a dose of no strength.
    fn dose_to(&mut self, what: Lasting, strength: f32, doses: f32) {
        if !strength.is_finite() || strength <= 0.0 {
            return;
        }
        let def = what.def();
        let most = doses * strength;
        let slot = &mut self.0[what as usize];
        *slot = Some(match *slot {
            None => Ail {
                strength,
                share: 1.0 / doses,
                left: def.first,
                next: def.every,
            },
            Some(on) => {
                let grown = (on.strength + strength).min(most.max(on.strength));
                Ail {
                    strength: grown,
                    share: (grown / most).min(1.0),
                    left: (on.left + def.more).min(def.longest),
                    next: on.next,
                }
            }
        });
    }

    /// Catches `share` of the strength of `from`, off one who died of it or
    /// under it (Contagion), for as long as it had left and never for less
    /// than a first dose lasts. The stronger and the longer of that and what
    /// is there already stays: the two are not added, so a whole room dying
    /// poisoned leaves no more on the last of it than the worst of them had.
    pub fn catch(&mut self, what: Lasting, from: Ail, share: f32) {
        if share <= 0.0 {
            return;
        }
        let def = what.def();
        let on = self.0[what as usize];
        let held = |of: fn(&Ail) -> f32| on.as_ref().map_or(0.0, of);
        self.0[what as usize] = Some(Ail {
            strength: held(|a| a.strength).max(from.strength * share),
            share: held(|a| a.share).max(from.share * share),
            left: held(|a| a.left).max(from.left).max(def.first),
            next: on.map_or(def.every, |a| a.next),
        });
    }

    /// Runs what is on it `dt` seconds on. For each toll taken, `took` is
    /// told what it was and how much health it costs.
    pub(crate) fn run(&mut self, dt: f32, mut took: impl FnMut(Lasting, f32)) {
        for what in Lasting::ALL {
            let slot = &mut self.0[what as usize];
            let Some(mut on) = *slot else {
                continue;
            };
            let every = what.def().every;
            on.left -= dt;
            on.next -= dt;
            // The last toll falls as it runs out: half a tick's grace, so
            // that no rounding of the clock can lose it.
            while on.next <= 0.5 * dt {
                on.next += every;
                took(what, on.strength * every);
            }
            *slot = (on.left > 0.5 * dt).then_some(on);
        }
    }
}

/// Contagion: every enemy that has died poisoned or bleeding hands a share
/// of it ([`crate::enchants::Gear::contagion`]) to whoever is nearest (see
/// [`next_to_catch`]). Run before [`tick`], which leaves nothing on the
/// dead.
pub fn pass_on(
    enemies: &mut [Enemy],
    fighter: &Fighter,
    grid: &impl TileGrid,
    events: &mut Vec<Event>,
) {
    let share = fighter.gear.contagion;
    if share <= 0.0 {
        return;
    }
    for i in 0..enemies.len() {
        if enemies[i].is_alive() {
            continue;
        }
        let had = Lasting::ALL.map(|what| (what, enemies[i].ails.take(what)));
        if had.iter().all(|(_, on)| on.is_none()) {
            continue;
        }
        let Some(next) = next_to_catch(enemies, grid, enemies[i].pos) else {
            continue;
        };
        let e = &mut enemies[next];
        for (what, on) in had {
            if let Some(on) = on {
                e.ails.catch(what, on, share);
            }
        }
        events.push(Event::Proc {
            enchant: Enchant::Contagion,
        });
        if had[Lasting::Poison as usize].1.is_some() {
            events.push(Event::Poisoned {
                kind: e.kind,
                pos: e.pos,
                share: e.ails.get(Lasting::Poison).map_or(0.0, |on| on.share),
            });
        }
    }
}

/// Who catches what one dying at `from` had on it: the nearest enemy still
/// up within [`CONTAGION_RADIUS`] and in its plain sight, if there is one
/// that anything can harm.
pub fn next_to_catch(enemies: &[Enemy], grid: &impl TileGrid, from: Vec2) -> Option<usize> {
    let far = |e: &Enemy| e.pos.distance(from) - e.stats.radius;
    (0..enemies.len())
        .filter(|&i| {
            let e = &enemies[i];
            e.is_alive()
                && !e.is_beyond_harm()
                && far(e) <= CONTAGION_RADIUS
                && line_of_sight(grid, from, e.pos)
        })
        .min_by(|&a, &b| far(&enemies[a]).total_cmp(&far(&enemies[b])))
}

/// Runs every enemy's [`Ails`] `dt` seconds on. Each toll is an
/// [`Event::PoisonBit`] where the enemy stands; one that dies of it dies as
/// from any blow of the player's, and gives them what a kill does. Nothing
/// stays on a boss that has let the player go (see
/// [`crate::combat::Mind::Returning`]): it is shed as it turns for home.
pub fn tick(enemies: &mut [Enemy], fighter: &mut Fighter, dt: f32, events: &mut Vec<Event>) {
    for enemy in enemies {
        if !enemy.is_alive() || enemy.is_returning() {
            enemy.ails = Ails::default();
            continue;
        }
        // On one the player has stepped out of the room of, it waits: it
        // neither bites nor wears off until they are back, or let go.
        if enemy.is_beyond_harm() {
            continue;
        }
        let open = fighter.has(Twist::Relic(Relic::OpenVein));
        if open && let Some(on) = &mut enemy.ails.0[Lasting::Bleed as usize] {
            on.left = Lasting::Bleed.def().longest;
        }
        let (mut toll, mut poison, mut blood) = (0.0, 0.0, 0.0);
        enemy.ails.run(dt, |what, health| {
            toll += health;
            match what {
                Lasting::Poison => poison += health,
                Lasting::Bleed => blood += health,
            }
        });
        if poison > 0.0 && enemy.is_staggered() && fighter.has(Twist::Festering) {
            fighter.tell(Twist::Festering, Some(enemy.pos), events);
            toll += poison * (FESTER - 1.0);
        }
        if toll <= 0.0 {
            continue;
        }
        let (kind, pos) = (enemy.kind, enemy.pos);
        if poison > 0.0 {
            events.push(Event::PoisonBit { kind, pos });
        }
        if blood > 0.0 {
            events.push(Event::Bled { kind, pos });
        }
        enemy.health -= toll;
        if enemy.health <= 0.0 {
            enemy.fall(events);
            fighter.reap(enemy.kind.kill_share(enemy.elite), false, events);
            if poison > 0.0 {
                let told = Told {
                    at: Some(pos),
                    ..Told::ALONE
                };
                fighter.moment(When::Withered, told, events);
            }
        }
    }
}

impl Fighter {
    /// Gives `enemy` a dose of `what` worth `strength`, as many of them as
    /// its row says counting, or [`LONG_DOSES`] of poison with Long Goodbye
    /// and [`OPEN_DOSES`] of bleeding with the Open Vein Dirk.
    pub fn dose(&self, enemy: &mut Enemy, what: Lasting, strength: f32, events: &mut Vec<Event>) {
        let few = what.def().doses;
        let long = what == Lasting::Poison && self.has(Twist::LongGoodbye);
        let was = enemy.ails.get(what).map_or(0.0, |on| on.strength);
        let open = what == Lasting::Bleed && self.has(Twist::Relic(Relic::OpenVein));
        let doses = match (long, open) {
            (true, _) => LONG_DOSES,
            (_, true) => OPEN_DOSES,
            _ => few,
        };
        enemy.ails.dose_to(what, strength, doses);
        let on = enemy.ails.get(what);
        // Told of from the first dose past what anyone's would hold.
        if long && on.is_some_and(|on| on.strength > was && on.share * doses > few + 1e-3) {
            self.tell(Twist::LongGoodbye, Some(enemy.pos), events);
        }
    }
}

/// Lands a dose of the player's venom on `enemy` (more than one for the
/// first blow after a Shadowstep, see [`Fighter::doses`]), if there is any
/// on their weapon and the enemy lived through the blow that carried it, and
/// was not a boss on its way home, whom nothing harms. A coated blade
/// ([`Fighter::coated`]) carries more, and has one hit fewer left however
/// many doses the hit gave.
pub fn envenom(fighter: &mut Fighter, enemy: &mut Enemy, events: &mut Vec<Event>) {
    if fighter.venom <= 0.0 || !enemy.is_alive() || enemy.is_beyond_harm() {
        return;
    }
    let mut dose = fighter.venom;
    if fighter.coated > 0 {
        fighter.coated -= 1;
        dose *= COATING;
    }
    for _ in 0..fighter.doses() {
        fighter.dose(enemy, Lasting::Poison, dose, events);
    }
    let share = enemy.ails.get(Lasting::Poison).map_or(0.0, |on| on.share);
    events.push(Event::Poisoned {
        kind: enemy.kind,
        pos: enemy.pos,
        share,
    });
}

/// Health a second one dose takes, as a share of the damage per second the
/// weapon deals before any attribute: a fifth of it with all the doses on.
pub const DOSE: f32 = 0.04;
/// How many doses poison grows by for one with Long Goodbye.
pub const LONG_DOSES: f32 = 8.0;
/// How many doses bleeding grows by off the Open Vein Dirk, which never lets
/// it stop.
pub const OPEN_DOSES: f32 = 7.0;
/// How many times as hard poison bites the staggered for one with Festering.
pub const FESTER: f32 = 3.0;
/// How many times as strong a dose is off a blade coated from a Venom Vial.
pub const COATING: f32 = 2.0;
/// How many hits a Venom Vial coats a blade for.
pub const COATED_HITS: u8 = 12;
/// How many hits a Barbed Oil lasts, each a dose of bleeding.
pub const OILED_HITS: u8 = 12;

/// Whether `kind` is a light weapon, that a Rogue's oil will run along.
pub fn light(kind: WeaponKind) -> bool {
    matches!(kind, WeaponKind::Dagger | WeaponKind::Sword)
}

/// What a dose that a passive leaves is measured by, for Bleeding and for
/// poison: the damage a second of the weapon in `ch`'s hand, as they wield
/// it, and what they wear for either.
pub fn dose(ch: &Character) -> (f32, f32) {
    let weapon = derived::weapon(ch);
    let blow = weapon.damage / (weapon.windup + weapon.recover).max(0.05);
    let dose = blow * traits::boons(ch).poison;
    (dose, dose)
}

/// Health a second one dose from `ch`'s weapon takes: [`DOSE`] of the damage
/// per second of a light weapon in their hand, times their spell power
/// (Wisdom's, and any perk on it) and what they wear for poison alone. 0
/// without the passive, or with anything else in hand.
pub fn venom(ch: &Character) -> f32 {
    if ch.class != Class::Rogue || !derived::held(ch).is_some_and(light) {
        return 0.0;
    }
    let weapon = derived::base_weapon(ch);
    let boons = traits::boons(ch);
    let power =
        derived::Derived::of(&ch.attributes()).spell_power * boons.spell_power * boons.poison;
    DOSE * weapon.damage / (weapon.windup + weapon.recover) * power
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        combat::{Combat, Controls, EnemyKind, Mind},
        grid::AsciiGrid,
        items::{Attribute, ItemIds, Place, Rarity, Slot},
        loot::{Smith, starting_character},
        rng::Rng,
    };

    const DT: f32 = 1.0 / 60.0;

    fn brute() -> Enemy {
        let mut e = Enemy::new(EnemyKind::Brute, false, 1, Vec2::new(2.5, 2.5));
        e.mind = Mind::Chasing;
        e
    }

    /// Runs `e`'s poison out, and says how much health it took and for how
    /// long.
    fn run_out(e: &mut Enemy) -> (f32, f32) {
        let (from, mut t) = (e.health, 0.0);
        let mut fighter = Fighter::default();
        while e.ails.get(Lasting::Poison).is_some() {
            tick(std::slice::from_mut(e), &mut fighter, DT, &mut Vec::new());
            t += DT;
            assert!(t < 60.0);
        }
        (from - e.health, t)
    }

    #[test]
    fn one_dose_lasts_three_seconds_and_takes_what_it_says() {
        let mut e = brute();
        e.ails.dose(Lasting::Poison, 2.0);
        let (took, t) = run_out(&mut e);
        assert!((took - 6.0).abs() < 1e-3, "{took}");
        assert!((t - 3.0).abs() < 0.03, "{t}");
    }

    #[test]
    fn every_hit_makes_it_longer_and_stronger_up_to_a_limit() {
        let def = Lasting::Poison.def();
        let mut e = brute();
        let mut last = (0.0, 0.0);
        for n in 1..=12 {
            e.ails.dose(Lasting::Poison, 2.0);
            let on = e.ails.get(Lasting::Poison).unwrap();
            assert!(on.strength >= last.0 && on.left >= last.1);
            assert_eq!(on.strength > last.0, n as f32 <= def.doses, "dose {n}");
            assert!((on.strength - 2.0 * (n as f32).min(def.doses)).abs() < 1e-4);
            assert!((0.0..=1.0).contains(&on.share));
            last = (on.strength, on.left);
        }
        assert_eq!(last, (10.0, def.longest));
        // A weaker dose on top neither thins it nor adds to it.
        e.ails.dose(Lasting::Poison, 0.5);
        assert_eq!(e.ails.get(Lasting::Poison).unwrap().strength, 10.0);
        // And none at all is none.
        let mut clean = brute();
        for nothing in [0.0, -1.0, f32::NAN] {
            clean.ails.dose(Lasting::Poison, nothing);
        }
        assert_eq!(clean.ails, Ails::default());
    }

    #[test]
    fn what_poison_kills_the_player_killed() {
        let mut e = brute();
        e.health = 3.0;
        let mut fighter = Fighter::default();
        fighter.gear.reaver = 10.0;
        fighter.stamina = 5.0;
        e.ails.dose(Lasting::Poison, 8.0);
        let mut events = Vec::new();
        for _ in 0..60 {
            tick(std::slice::from_mut(&mut e), &mut fighter, DT, &mut events);
        }
        let died = |ev: &&Event| matches!(ev, Event::EnemyDied { .. });
        assert_eq!(events.iter().filter(died).count(), 1);
        assert!(matches!(e.mind, Mind::Dying { .. }));
        assert_eq!(e.health, 0.0);
        assert!(fighter.stamina > 5.0, "a kill like any other");
        // It is not poisoned any more, and nothing bites the dead.
        assert_eq!(e.ails, Ails::default());
        let bites = |ev: &&Event| matches!(ev, Event::PoisonBit { .. });
        assert_eq!(events.iter().filter(bites).count(), 1);
    }

    #[test]
    fn festering_poison_bites_the_staggered_three_times_as_hard() {
        // What two seconds of poison worth 2 a second take.
        let took = |key: Option<&str>, reeling: bool, what: Lasting| {
            let mut fighter = Fighter::default();
            fighter.take_rules(key.into_iter().flat_map(crate::training::rules_of));
            let mut e = brute();
            if reeling {
                e.mind = Mind::Staggered {
                    t: 0.0,
                    length: 10.0,
                };
            }
            e.ails.dose(what, 2.0);
            let (from, mut events) = (e.health, Vec::new());
            for _ in 0..121 {
                tick(std::slice::from_mut(&mut e), &mut fighter, DT, &mut events);
            }
            let told = |e: &&Event| matches!(e, Event::Perk { .. });
            (from - e.health, events.iter().filter(told).count())
        };
        let perk = Some("festering");
        assert_eq!(took(perk, true, Lasting::Poison), (12.0, 4));
        assert_eq!(took(perk, false, Lasting::Poison), (4.0, 0));
        assert_eq!(took(perk, true, Lasting::Bleed), (4.0, 0));
        assert_eq!(took(None, true, Lasting::Poison), (4.0, 0));
    }

    #[test]
    fn contagion_hands_on_its_share_of_eight_doses_too() {
        let mut fighter = Fighter::default();
        fighter.take_rules(crate::training::rules_of("long-goodbye"));
        let (mut e, mut next) = (brute(), Ails::default());
        for _ in 0..8 {
            fighter.dose(&mut e, Lasting::Poison, 2.0, &mut Vec::new());
        }
        let whole = e.ails.get(Lasting::Poison).unwrap();
        assert_eq!((whole.strength, whole.share), (16.0, 1.0));
        next.catch(Lasting::Poison, whole, 0.5);
        let caught = next.get(Lasting::Poison).unwrap();
        assert_eq!((caught.strength, caught.share), (8.0, 0.5));
        // And builds on from there, to eight and no further.
        e.ails = next;
        for _ in 0..8 {
            fighter.dose(&mut e, Lasting::Poison, 2.0, &mut Vec::new());
        }
        assert_eq!(e.ails.get(Lasting::Poison).unwrap().strength, 16.0);
    }

    #[test]
    fn a_poisoned_bloat_swells_and_bursts_like_any_slain() {
        let mut e = Enemy::new(EnemyKind::Bloat, false, 1, Vec2::new(2.5, 2.5));
        e.health = 1.0;
        e.ails.dose(Lasting::Poison, 8.0);
        for _ in 0..40 {
            let mut fighter = Fighter::default();
            tick(
                std::slice::from_mut(&mut e),
                &mut fighter,
                DT,
                &mut Vec::new(),
            );
        }
        assert!(matches!(e.mind, Mind::Swelling { .. }));
    }

    /// A hall with a wall across it at the sixth row.
    fn walled() -> AsciiGrid {
        let mut rows = vec!["############"];
        rows.extend(["#..........#"; 5]);
        rows.push("############");
        rows.extend(["#..........#"; 5]);
        rows.push("############");
        AsciiGrid::new(&rows)
    }

    /// A fight with Contagion worn at `share`, against ghouls standing at
    /// each of `at`, the first of them dead with poison of 10 on it.
    fn catching(share: f32, at: &[Vec2]) -> (Vec<Enemy>, Fighter) {
        let mut fighter = Fighter::default();
        fighter.gear.contagion = share;
        let mut foes: Vec<Enemy> = at
            .iter()
            .map(|&pos| Enemy::new(EnemyKind::Ghoul, false, 1, pos))
            .collect();
        for _ in 0..5 {
            foes[0].ails.dose(Lasting::Poison, 2.0);
        }
        foes[0].mind = Mind::Dying { t: 0.0 };
        (foes, fighter)
    }

    fn strength(e: &Enemy) -> f32 {
        e.ails.get(Lasting::Poison).map_or(0.0, |on| on.strength)
    }

    #[test]
    fn contagion_hands_a_share_of_the_poison_to_the_nearest() {
        let (dead, near, far) = (
            Vec2::new(2.5, 3.5),
            Vec2::new(4.5, 3.5),
            Vec2::new(5.0, 3.5),
        );
        let (mut foes, fighter) = catching(0.6, &[dead, far, near]);
        let mut events = Vec::new();
        pass_on(&mut foes, &fighter, &walled(), &mut events);
        let caught = foes[2].ails.get(Lasting::Poison).expect("the nearest");
        assert!((caught.strength - 6.0).abs() < 1e-4, "{caught:?}");
        assert_eq!(caught.left, Lasting::Poison.def().longest);
        assert_eq!((strength(&foes[0]), strength(&foes[1])), (0.0, 0.0));
        let told = Event::Proc {
            enchant: Enchant::Contagion,
        };
        assert_eq!(events[0], told);
        assert!(matches!(events[1], Event::Poisoned { pos, .. } if pos == near));
        // Once: there is nothing left on the body to hand on.
        pass_on(&mut foes, &fighter, &walled(), &mut events);
        assert_eq!(events.len(), 2);
    }

    #[test]
    fn contagion_hands_on_blood_as_it_does_poison() {
        let at = [Vec2::new(2.5, 3.5), Vec2::new(4.5, 3.5)];
        let (mut foes, fighter) = catching(0.5, &at);
        foes[0].ails.take(Lasting::Poison);
        foes[0].ails.dose(Lasting::Bleed, 4.0);
        let mut events = Vec::new();
        pass_on(&mut foes, &fighter, &walled(), &mut events);
        let caught = foes[1].ails.get(Lasting::Bleed).unwrap();
        assert_eq!(caught.strength, 2.0);
        assert!(foes[1].ails.get(Lasting::Poison).is_none());
        let enchant = Enchant::Contagion;
        assert_eq!(events, [Event::Proc { enchant }], "and no one is poisoned");
    }

    #[test]
    fn contagion_reaches_no_one_far_off_or_behind_a_wall_or_past_harm() {
        let dead = Vec2::new(2.5, 5.5);
        let none = |share: f32, other: Enemy| {
            let (mut foes, fighter) = catching(share, &[dead]);
            foes.push(other);
            let mut events = Vec::new();
            pass_on(&mut foes, &fighter, &walled(), &mut events);
            assert!(events.is_empty());
            assert_eq!(strength(&foes[1]), 0.0);
        };
        let ghoul = |pos| Enemy::new(EnemyKind::Ghoul, false, 1, pos);
        let beside = Vec2::new(4.0, 5.5);
        none(0.0, ghoul(beside));
        none(0.6, ghoul(Vec2::new(8.5, 5.5)));
        none(0.6, ghoul(Vec2::new(2.5, 7.5)));
        let mut home = Enemy::new(EnemyKind::Lord, false, 1, beside);
        home.mind = Mind::Returning { t: 0.0 };
        none(0.6, home);
    }

    #[test]
    fn contagion_dies_away_as_it_spreads_and_never_piles_up() {
        // Handed on and on, each has less of it to take than the last, and
        // all of them between them a sum with an end.
        let share = Enchant::Contagion.cap() as f32 / 100.0;
        let mut e = brute();
        for _ in 0..5 {
            e.ails.dose(Lasting::Poison, 2.0);
        }
        let mut on = e.ails.get(Lasting::Poison).unwrap();
        let first = on.owed();
        let mut rest = 0.0;
        for _ in 0..50 {
            let mut next = Ails::default();
            next.catch(Lasting::Poison, on, share);
            let caught = next.get(Lasting::Poison).unwrap();
            assert!(caught.owed() < on.owed());
            rest += caught.owed();
            on = caught;
        }
        assert!(rest < 5.0 * first, "{rest} from {first}");
        // Two dying at once leave what the worse of them had, and a weak
        // catch takes nothing off a strong poison.
        let mut both = e.ails;
        let whole = both.get(Lasting::Poison).unwrap();
        both.catch(Lasting::Poison, whole, share);
        both.catch(Lasting::Poison, whole, share);
        assert_eq!(both.get(Lasting::Poison), Some(whole));
    }

    #[test]
    fn one_who_dies_of_the_poison_hands_it_on_in_the_fight() {
        let mut combat = Combat::new();
        combat.fighter.gear.contagion = 0.5;
        let (one, other) = (Vec2::new(3.5, 1.5), Vec2::new(5.0, 1.5));
        combat.enemies = [one, other]
            .map(|at| Enemy::new(EnemyKind::Ghoul, false, 1, at))
            .to_vec();
        combat.enemies[0].health = 0.5;
        combat.enemies[0].ails.dose(Lasting::Poison, 4.0);
        let mut events = Vec::new();
        for _ in 0..40 {
            let mut pos = Vec2::new(8.5, 10.5);
            let still = Controls::default();
            combat.tick(&walled(), &mut pos, Vec2::NEG_Y, still, DT, &mut events);
        }
        assert!(!combat.enemies[0].is_alive());
        assert_eq!(strength(&combat.enemies[1]), 2.0);
        let told = |e: &&Event| matches!(e, Event::Proc { .. });
        assert_eq!(events.iter().filter(told).count(), 1);
    }

    #[test]
    fn a_coated_blade_poisons_twice_as_strongly_until_it_is_wiped() {
        let mut fighter = Fighter {
            venom: 1.0,
            coated: 2,
            ..Fighter::default()
        };
        for want in [2.0, 2.0, 1.0] {
            let mut e = brute();
            envenom(&mut fighter, &mut e, &mut Vec::new());
            assert_eq!(e.ails.get(Lasting::Poison).unwrap().strength, want);
        }
        assert_eq!(fighter.coated, 0);
    }

    #[test]
    fn a_boss_on_its_way_home_sheds_it_and_takes_no_more() {
        let mut fighter = Fighter {
            venom: 5.0,
            coated: 2,
            ..Fighter::default()
        };
        let mut boss = Enemy::new(EnemyKind::Lord, false, 1, Vec2::ZERO);
        let mut events = Vec::new();
        envenom(&mut fighter, &mut boss, &mut events);
        assert!(boss.ails.get(Lasting::Poison).is_some());
        assert_eq!((events.len(), fighter.coated), (1, 1));

        boss.mind = crate::combat::Mind::Returning { t: 0.0 };
        let health = boss.health;
        let mut foes = [boss];
        for _ in 0..120 {
            tick(&mut foes, &mut fighter, DT, &mut events);
        }
        assert_eq!(foes[0].ails.get(Lasting::Poison), None);
        assert_eq!(foes[0].health, health);
        // Nor does a blow leave more on it, or cost the blade its coat.
        envenom(&mut fighter, &mut foes[0], &mut events);
        assert_eq!(foes[0].ails.get(Lasting::Poison), None);
        assert_eq!((events.len(), fighter.coated), (1, 1));
    }

    #[test]
    fn a_blow_leaves_it_behind_and_it_goes_on_working() {
        let mut rows = vec!["############"];
        rows.extend(["#..........#"; 10]);
        rows.push("############");
        let grid = AsciiGrid::new(&rows);
        let mut combat = Combat::new();
        combat.fighter.weapon = crate::combat::Weapon::of(WeaponKind::Dagger, 5.0);
        combat.fighter.venom = 1.0;
        let at = Vec2::new(5.5, 5.5);
        let kind = EnemyKind::Brute;
        combat.enemies = vec![Enemy::new(kind, false, 1, at - Vec2::Y)];
        let mut events = Vec::new();
        for i in 0..45 {
            let mut pos = at;
            let controls = Controls::tap(i == 0);
            combat.tick(&grid, &mut pos, Vec2::NEG_Y, controls, DT, &mut events);
        }
        let place = |f: fn(&Event) -> bool| events.iter().position(f);
        let struck = place(|e| matches!(e, Event::Struck { .. })).expect("it lands");
        let dosed = place(|e| matches!(e, Event::Poisoned { .. })).expect("and poisons");
        let bit = place(|e| matches!(e, Event::PoisonBit { .. })).expect("which bites");
        assert!(struck < dosed && dosed < bit);
        // A bite is not a blow: only the dagger struck.
        let blows = events.iter().filter(|e| matches!(e, Event::Struck { .. }));
        assert_eq!(blows.count(), 1);
        let lost = combat.enemies[0].stats.max_health - combat.enemies[0].health;
        assert!((lost - 5.5).abs() < 1e-3, "{lost}");
    }

    #[test]
    fn only_a_rogue_with_a_light_weapon_has_venom_and_wisdom_makes_it_worse() {
        for class in Class::ALL {
            let mut ch = starting_character(class, 3, &mut ItemIds::new());
            assert_eq!(venom(&ch) > 0.0, class == Class::Rogue, "{class:?}");
            for kind in WeaponKind::ALL {
                let mut rng = Rng::new(4);
                let mut ids = ItemIds::new();
                let weapon = Smith::new(&mut rng, &mut ids, class, 1).weapon(kind, Rarity::Common);
                let _ = ch.inventory.take(Place::Equipped(Slot::MainHand));
                let _ = ch.inventory.take(Place::Equipped(Slot::OffHand));
                let at = ch.inventory.add(weapon).unwrap();
                ch.inventory.equip(at).unwrap();
                let has = venom(&ch) > 0.0;
                assert_eq!(
                    has,
                    class == Class::Rogue && light(kind),
                    "{class:?} {kind:?}"
                );
            }
        }
        let mut ch = starting_character(Class::Rogue, 3, &mut ItemIds::new());
        let before = venom(&ch);
        let wise = ch.base.get(Attribute::Wisdom) + 10;
        ch.base.set(Attribute::Wisdom, wise);
        assert!(venom(&ch) > 1.15 * before);
    }

    #[test]
    fn a_poison_modifier_worn_has_a_dose_bite_harder() {
        use crate::modifiers::{Modifier, test_support};
        let took = |power: u32| {
            let mut ch = starting_character(Class::Rogue, 3, &mut ItemIds::new());
            test_support::wear(&mut ch, &[(Modifier::Poison, power)]);
            let mut e = brute();
            e.ails.dose(Lasting::Poison, venom(&ch));
            run_out(&mut e).0
        };
        let grown = took(Modifier::Poison.def().cap) / took(0);
        let want = 1.0 + test_support::most(Modifier::Poison);
        assert!((grown - want).abs() < 0.01, "{grown} for {want}");
    }

    #[test]
    fn at_its_strongest_it_is_a_fifth_of_the_weapon_and_never_the_whole_fight() {
        let ch = starting_character(Class::Rogue, 3, &mut ItemIds::new());
        let weapon = derived::base_weapon(&ch);
        let full = Lasting::Poison.def().doses * venom(&ch);
        let share = full * (weapon.windup + weapon.recover) / weapon.damage;
        assert!((0.15..=0.25).contains(&share), "{share}");
    }
}
