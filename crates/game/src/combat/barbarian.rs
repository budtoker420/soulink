//! What the Barbarian's own passives change in the fight ([`Twist`], spec
//! 4.6): skills paid for in blood, a Whirl that comes round again, and the
//! red mist. The skills themselves, Whirl and War Cry, are the fight's own
//! ([`Combat::land_skill`]).

use super::{rules::*, *};

/// Blood Price: the share of their health below which it holds.
const BLOOD_PRICE: f32 = 0.5;
/// Avalanche: how many a Whirl has to strike, and the most seconds it then
/// has to wait.
const AVALANCHE_STRUCK: usize = 3;
const AVALANCHE_WAIT: f32 = 2.0;
/// Avalanche: the share of its stamina the Whirl gives back. With Second
/// Wind's and Drumbeat's on top it still costs something (docs/DESIGN.md, 7).
const AVALANCHE_BACK: f32 = 1.0 / 3.0;
/// Red Mist: the share of speed and of damage each bleeding enemy near is worth, and the
/// most of it.
const MIST: f32 = 0.06;
const MIST_CAP: f32 = 0.24;

impl Fighter {
    /// Whether a skill costs nothing now: with Blood Price, on low health.
    pub fn skills_are_free(&self) -> bool {
        self.has(Twist::BloodPrice) && self.health < BLOOD_PRICE * self.max_health
    }

    /// The share of speed being Quickened adds, Red Mist's with it: never
    /// more than [`QUICK_CAP`] between them.
    pub fn quickness(&self) -> f32 {
        (self.knack.quick + self.mist()).min(QUICK_CAP)
    }

    /// What Red Mist adds, to speed and to damage alike.
    pub(super) fn mist(&self) -> f32 {
        if self.has(Twist::RedMist) {
            (MIST * self.knack.about.bleeding as f32).min(MIST_CAP)
        } else {
            0.0
        }
    }

    /// A Whirl has landed, on whom `events` tells from `told` on. With
    /// Avalanche it is soon ready again, and paid for in part, if it struck
    /// enough of them.
    pub(super) fn whirled(&mut self, told: usize, events: &mut Vec<Event>) {
        let struck = |e: &&Event| matches!(e, Event::Struck { .. } | Event::EnemyGuarded { .. });
        if self.has(Twist::Avalanche)
            && events[told..].iter().filter(struck).count() >= AVALANCHE_STRUCK
            && self.ready_in(Skill::Whirl, AVALANCHE_WAIT)
        {
            if let Cost::Stamina(cost) = Skill::Whirl.def().cost
                && !self.skills_are_free()
            {
                self.stamina = (self.stamina + AVALANCHE_BACK * cost).min(self.max_stamina);
            }
            self.tell(Twist::Avalanche, None, events);
        }
    }
}

/// What each of the Barbarian's passives does in the fight, and when it does
/// nothing.
#[cfg(test)]
mod tests {
    use super::{super::rules::tests::*, *};

    const HEAVY: Stroke = Stroke::Heavy { charge: 0.0 };
    const LIGHT: Stroke = Stroke::Light { step: 1 };

    /// A Barbarian's fight with the perks `keys` and both skills, among
    /// skeletons at `at`.
    fn among(keys: &[&str], at: &[Vec2]) -> Combat {
        let mut c = fight(keys, WeaponKind::Sword);
        c.fighter.learn([Some(Skill::Whirl), Some(Skill::WarCry)]);
        c.enemies
            .extend(at.iter().map(|&pos| foe(EnemyKind::Skeleton, pos)));
        c
    }

    fn bleeding(e: &Enemy) -> bool {
        e.ails.get(crate::poison::Lasting::Bleed).is_some()
    }

    fn lost(e: &Enemy) -> f32 {
        1000.0 - e.health
    }

    #[test]
    fn thick_hide_answers_a_hard_blow_with_a_harder_one() {
        let mut c = among(&["thick-hide"], &[before(0.9)]);
        // A blow that takes less than a tenth of their 200 health is none.
        assert_eq!(told(&struck(&mut c, 0, 19.0, None).1, "thick-hide"), 0);
        swing(&mut c, LIGHT);
        nearly(lost(&c.enemies[0]), 10.0);
        assert_eq!(told(&struck(&mut c, 0, 20.0, None).1, "thick-hide"), 1);
        swing(&mut c, LIGHT);
        nearly(lost(&c.enemies[0]), 10.0 + 12.5);
        // The one blow and no more.
        swing(&mut c, LIGHT);
        nearly(lost(&c.enemies[0]), 10.0 + 12.5 + 10.0);
    }

    #[test]
    fn heavy_hands_open_a_wound_with_a_heavy_or_a_whirl() {
        let mut c = among(&["heavy-hands"], &[before(0.9)]);
        for light in [LIGHT, Stroke::Light { step: 2 }, Stroke::Finisher] {
            swing(&mut c, light);
            assert!(!bleeding(&c.enemies[0]), "{light:?}");
        }
        swing(&mut c, HEAVY);
        assert!(bleeding(&c.enemies[0]));
        let mut c = among(&["heavy-hands"], &[before(0.9), HERE - NORTH]);
        skill(&mut c, 0);
        assert!(c.enemies.iter().all(bleeding));
    }

    #[test]
    fn second_wind_comes_of_breaking_a_footing() {
        let mut c = among(&["second-wind"], &[before(0.9)]);
        c.fighter.stamina = 50.0;
        // One that keeps its feet gives nothing, nor one off them already.
        swing(&mut c, HEAVY);
        nearly(c.fighter.stamina, 50.0);
        c.enemies[0].poise = 1.0;
        swing(&mut c, LIGHT);
        nearly(c.fighter.stamina, 62.0);
        c.fighter.tick_knack(1.0);
        swing(&mut c, LIGHT);
        nearly(c.fighter.stamina, 62.0);
        // Turning its blow aside does it too.
        c.enemies[0].mind = Mind::Recovering { t: 0.0 };
        let (outcome, _) = struck(&mut c, 0, 5.0, Some(0.0));
        assert_eq!(outcome, Outcome::Parried);
        nearly(c.fighter.stamina, 74.0);
    }

    #[test]
    fn bulwark_stores_up_blows_blocked_and_no_others() {
        let mut c = among(&["bulwark"], &[before(0.9)]);
        struck(&mut c, 0, 5.0, None);
        struck(&mut c, 0, 5.0, Some(0.0));
        assert_eq!(c.fighter.knack.edge, 0.0);
        for blocks in 1..=5 {
            c.fighter.stamina = 100.0;
            let (outcome, _) = struck(&mut c, 0, 5.0, Some(1.0));
            assert_eq!(outcome, Outcome::Blocked);
            nearly(c.fighter.knack.edge, (0.15 * blocks as f32).min(0.6));
        }
    }

    #[test]
    fn a_guard_that_is_unbowed_holds_against_what_would_break_it() {
        // Far more than there is stamina for.
        let block = |keys: &[&str], stamina: f32| {
            let mut c = among(keys, &[before(0.9)]);
            c.fighter.stamina = stamina;
            let (outcome, _) = struck(&mut c, 0, 150.0, Some(1.0));
            (outcome, c.fighter.stamina)
        };
        assert_ne!(block(&[], 100.0).0, Outcome::Blocked);
        for key in ["bulwark", "unmoved"] {
            let (outcome, left) = block(&[key], 100.0);
            let c = among(&[], &[]);
            assert_eq!(outcome, Outcome::Blocked, "{key}");
            nearly(left, 100.0 - c.fighter.max_stamina * UNBOWED_COST);
            assert_ne!(block(&[key], 20.0).0, Outcome::Blocked, "{key}, winded");
        }
    }

    #[test]
    fn earthshaker_wears_at_those_near_one_a_heavy_breaks() {
        let at = [before(0.9), before(2.5), before(5.0)];
        for (stroke, poise, shaken) in
            [(HEAVY, 1.0, true), (LIGHT, 1.0, false), (HEAVY, 1e3, false)]
        {
            let mut c = among(&["earthshaker"], &at);
            c.enemies[0].poise = poise;
            swing(&mut c, stroke);
            go(&mut c, Controls::default(), DT);
            let near = c.enemies[1].poise;
            nearly(near, if shaken { 940.0 } else { 1000.0 });
            nearly(c.enemies[2].poise, 1000.0);
            assert_eq!(lost(&c.enemies[1]), 0.0);
        }
    }

    #[test]
    fn butcher_mends_by_the_bleeding_he_kills() {
        for (stroke, first, mended) in [(HEAVY, true, 16.0), (LIGHT, false, 0.0)] {
            let mut c = among(&["heavy-hands", "butcher"], &[before(0.9)]);
            c.fighter.health = 100.0;
            if first {
                swing(&mut c, stroke);
            }
            c.enemies[0].health = 1.0;
            swing(&mut c, stroke);
            assert!(!c.enemies[0].is_alive());
            nearly(c.fighter.health, 100.0 + mended);
        }
    }

    #[test]
    fn drumbeat_hurries_the_skills_a_second_for_a_stagger() {
        let mut c = among(&["drumbeat"], &[before(0.9), before(2.0), HERE - NORTH]);
        c.fighter.cooldowns[0] = 8.0;
        c.fighter.stamina = 50.0;
        // Three thrown off their feet at once are one beat: of the skills
        // and of the wind both.
        let events = skill(&mut c, 1);
        assert_eq!(told(&events, "drumbeat"), 2);
        let gone = Skill::WarCry.def().windup.seconds(0.0);
        let left = c.fighter.cooldowns[0];
        assert!((left - (8.0 - 1.0 - gone)).abs() < 3.0 * DT, "{left}");
        let own = Skill::WarCry.def().cooldown - 1.0 - gone;
        assert!((c.fighter.cooldowns[1] - own).abs() < 3.0 * DT);
        // One who stands firm is none.
        c.fighter.tick_knack(1.0);
        (c.enemies[0].mind, c.enemies[0].poise) = (Mind::Recovering { t: 0.0 }, 1000.0);
        assert_eq!(told(&swing(&mut c, HEAVY), "drumbeat"), 0);
    }

    #[test]
    fn blood_price_lets_the_wounded_use_their_skills_for_nothing() {
        let mut c = among(&["blood-price"], &[]);
        (c.fighter.health, c.fighter.stamina) = (100.0, 5.0);
        assert_eq!(c.fighter.skill_refusal(0), Some(Refusal::Stamina));
        c.fighter.health = 99.0;
        assert_eq!(c.fighter.skill_refusal(0), None);
        let events = skill(&mut c, 0);
        assert_eq!(told(&events, "blood-price"), 1);
        assert!(c.fighter.stamina >= 5.0);
        // With the stamina for it, it still costs those who are well.
        let mut c = among(&["blood-price"], &[]);
        assert_eq!(told(&skill(&mut c, 0), "blood-price"), 0);
        assert!(c.fighter.stamina < 80.0);
    }

    #[test]
    fn practised_sharpens_the_skill_s_own_blow_and_waits_before_the_next() {
        let practised = |c: &mut Combat| {
            // Rested, whatever the last one left them at.
            let f = &mut c.fighter;
            (f.swing, f.skill_queued, f.cooldowns) = (Swing::Ready, None, [0.0; SLOTS]);
            let events = skill(c, 0);
            let used = |e: &&Event| matches!(e, Event::SkillStarted { .. });
            let told = Event::Proc {
                enchant: Enchant::Practised,
            };
            (
                events.iter().filter(used).count(),
                events.iter().filter(|e| **e == told).count(),
            )
        };
        let whirl = |gear: f32| {
            let mut c = among(&[], &[before(0.9), HERE - NORTH]);
            c.fighter.gear.practised = gear;
            assert_eq!(practised(&mut c), (1, usize::from(gear > 0.0)));
            c
        };
        // Everyone it strikes has it, and the next blow does not.
        let (plain, mut keen) = (whirl(0.0), whirl(0.3));
        for (e, was) in keen.enemies.iter().zip(&plain.enemies) {
            nearly(lost(e), 1.3 * lost(was));
        }
        assert_eq!(keen.fighter.knack.edge, 0.0);
        // A Whirl that is back at once (Avalanche) and free (Blood Price)
        // finds it waiting.
        keen.fighter.stamina = 100.0;
        assert_eq!(practised(&mut keen), (1, 0));
        keen.fighter.tick_gear(false, PRACTISED_EVERY);
        keen.fighter.stamina = 100.0;
        assert_eq!(practised(&mut keen), (1, 1));
        // One refused gives nothing.
        let mut c = among(&[], &[]);
        (c.fighter.gear.practised, c.fighter.stamina) = (0.3, 0.0);
        assert_eq!(practised(&mut c), (0, 0));
        assert_eq!((c.fighter.knack.edge, c.fighter.honed), (0.0, 0.0));
    }

    #[test]
    fn last_stand_is_for_the_blow_that_would_kill() {
        let mut c = among(&["last-stand"], &[before(0.9)]);
        assert_eq!(told(&struck(&mut c, 0, 199.0, None).1, "last-stand"), 0);
        nearly(c.fighter.health, 1.0);
        c.fighter.health = 150.0;
        assert_eq!(told(&struck(&mut c, 0, 500.0, None).1, "last-stand"), 1);
        nearly(c.fighter.health, 1.0);
        nearly(c.fighter.knack.ward, 40.0);
        struck(&mut c, 0, 500.0, None);
        assert!(c.fighter.is_dead());
    }

    #[test]
    fn executioner_ends_the_staggered_and_the_weak_but_no_boss() {
        let reeling = Mind::Staggered {
            t: 0.0,
            length: 9.0,
        };
        let steady = Mind::Recovering { t: 0.0 };
        for (kind, mind, health, dies) in [
            (EnemyKind::Skeleton, reeling, 333.0, true),
            (EnemyKind::Skeleton, reeling, 334.0, false),
            (EnemyKind::Skeleton, steady, 333.0, false),
            (EnemyKind::TombGuardian, reeling, 333.0, false),
        ] {
            let mut c = among(&["executioner"], &[]);
            let mut e = foe(kind, before(1.0));
            (e.mind, e.health) = (mind, health);
            c.enemies.push(e);
            swing(&mut c, LIGHT);
            assert!(lost(&c.enemies[0]) > 1000.0 - health);
            assert_eq!(!c.enemies[0].is_alive(), dies, "{kind:?} at {health}");
        }
    }

    #[test]
    fn avalanche_brings_a_whirl_round_again_if_it_struck_three() {
        let at = [before(0.9), HERE - NORTH, HERE + Vec2::X];
        for (keys, struck, left) in [
            (&["avalanche"][..], 3, AVALANCHE_WAIT),
            (&["avalanche"], 2, 7.85),
            (&[], 3, 7.85),
        ] {
            let mut c = among(keys, &at[..struck]);
            skill(&mut c, 0);
            let wait = c.fighter.cooldowns[0];
            assert!((wait - left).abs() < 0.1, "{struck}: {wait}");
        }
    }

    #[test]
    fn no_skill_gives_back_more_stamina_than_it_costs() {
        let at = [before(0.9), HERE - NORTH, HERE + Vec2::X];
        let all = ["second-wind", "avalanche", "drumbeat"];
        for (slot, cost) in [(0, 30.0), (1, 20.0)] {
            let mut c = among(&all, &at);
            for e in &mut c.enemies {
                e.stats.poise = 1.0;
            }
            c.fighter.stamina = 60.0;
            skill(&mut c, slot);
            let spent = 60.0 - c.fighter.stamina;
            assert!(spent > 0.0 && spent < cost, "{slot}: {spent}");
        }
        // One Blood Price has paid for gives nothing back.
        let mut c = among(&["avalanche", "blood-price"], &at);
        (c.fighter.health, c.fighter.stamina) = (20.0, 60.0);
        let mut events = Vec::new();
        c.enemies.iter().for_each(|_| {
            events.push(Event::EnemyGuarded {
                kind: EnemyKind::Skeleton,
                pos: HERE,
            });
        });
        c.fighter.cooldowns[0] = 8.0;
        c.fighter.whirled(0, &mut events);
        assert_eq!(told(&events, "avalanche"), 1);
        assert_eq!(c.fighter.stamina, 60.0);
    }

    #[test]
    fn red_mist_quickens_by_the_bleeding_near() {
        let at = [0.9, 1.8, 2.7, 3.6, 4.5].map(before);
        let quick = |keys: &[&str], bled: usize, far: bool| {
            let mut c = among(keys, &at);
            c.enemies
                .push(foe(EnemyKind::Skeleton, Vec2::new(1.5, 11.5)));
            let skip = if far { 5 } else { 0 };
            for e in c.enemies.iter_mut().skip(skip).take(bled) {
                let what = crate::poison::Lasting::Bleed;
                c.fighter.lace(e, what, 1, 1.0, &mut Vec::new());
            }
            go(&mut c, Controls::default(), DT);
            c
        };
        for (bled, share) in [(0, 0.0), (2, 0.12), (4, 0.24), (5, 0.24)] {
            nearly(quick(&["red-mist"], bled, false).fighter.quickness(), share);
        }
        assert_eq!(quick(&["red-mist"], 1, true).fighter.quickness(), 0.0);
        assert_eq!(quick(&[], 5, false).fighter.quickness(), 0.0);
        // No more with a quickening on top of it than one can give.
        let mut c = quick(&["red-mist"], 5, false);
        let (windup, _) = among(&[], &[]).fighter.swing_times();
        c.fighter.quicken(0.2, 2.0);
        nearly(c.fighter.swing_times().0, windup / (1.0 + QUICK_CAP));
    }
}
