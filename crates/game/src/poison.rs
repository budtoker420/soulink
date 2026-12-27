//! What lasts on an enemy after the blow that brought it (spec 4.3): so far
//! only the Rogue's poison.
//!
//! A [`Lasting`] effect has a row of numbers ([`Lasting::def`]), and every
//! enemy carries [`Ails`], room for one [`Ail`] of each. A dose starts it or
//! makes it longer and stronger; time runs it down, and every so often it
//! takes its toll in health ([`tick`]). It is no blow: it does not shove,
//! stagger or wake anyone, nor hurt the more for a stagger. What it kills
//! the player has killed. To add another: its variant in [`Lasting`] and in
//! [`Lasting::ALL`], its row, and whatever gives a dose of it.
//!
//! The poison itself is on the blades of whoever's passive it is
//! ([`crate::traits::POISONED_WEAPON`]): [`venom`] says how strong a dose
//! their weapon gives, and each hit with it gives one.

use crate::{
    classes::Class,
    combat::{Enemy, Event, Fighter},
    derived,
    items::Character,
    traits,
    weapons::WeaponKind,
};

/// Something that stays on an enemy and wears it down.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Lasting {
    Poison,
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
    pub const ALL: [Lasting; 1] = [Lasting::Poison];

    pub const fn def(self) -> &'static LastingDef {
        match self {
            Self::Poison => &LastingDef {
                first: 3.0,
                more: 1.0,
                longest: 7.0,
                doses: 5.0,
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

/// Everything at work on one enemy: room for one of each [`Lasting`].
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

    /// Gives one more dose of `what`, worth `strength` health a second. It
    /// adds to what is there, in time and in strength, up to the row's
    /// limits; a weak dose never thins a strong one. Nothing comes of a dose
    /// of no strength.
    pub fn dose(&mut self, what: Lasting, strength: f32) {
        if !strength.is_finite() || strength <= 0.0 {
            return;
        }
        let def = what.def();
        let most = def.doses * strength;
        let slot = &mut self.0[what as usize];
        *slot = Some(match *slot {
            None => Ail {
                strength,
                share: 1.0 / def.doses,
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

    /// Runs what is on it `dt` seconds on. For each toll taken, `took` is
    /// told what it was and how much health it costs.
    fn run(&mut self, dt: f32, mut took: impl FnMut(Lasting, f32)) {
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
        let mut toll = 0.0;
        enemy.ails.run(dt, |_, health| toll += health);
        if toll <= 0.0 {
            continue;
        }
        events.push(Event::PoisonBit {
            kind: enemy.kind,
            pos: enemy.pos,
        });
        enemy.health -= toll;
        if enemy.health <= 0.0 {
            enemy.fall(events);
            fighter.reap(enemy.kind.kill_share(enemy.elite), false, events);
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
        enemy.ails.dose(Lasting::Poison, dose);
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
/// How many times as strong a dose is off a blade coated from a Venom Vial.
pub const COATING: f32 = 2.0;
/// How many hits a Venom Vial coats a blade for.
pub const COATED_HITS: u8 = 12;

/// Whether `kind` is a light weapon, that a Rogue's oil will run along.
pub fn light(kind: WeaponKind) -> bool {
    matches!(kind, WeaponKind::Dagger | WeaponKind::Sword)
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
    use engine::glam::Vec2;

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
