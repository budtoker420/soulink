//! What the Ranger's passives change in the fight that no row of data can
//! say (spec 4.6, [`Twist`]), with the tests of all of them.

use super::*;

/// Full Quiver: how many arrows a Volley is.
pub const FULL_QUIVER: usize = 5;
/// Through and Through: the share a Piercing Shot deals more for each enemy
/// it has gone through.
pub const THROUGH_SHARE: f32 = 0.5;
/// Stillness: the share more its arrow deals.
pub const STILL_SHARE: f32 = 0.5;
/// Carry Through: how far an arrow turns aside for the next enemy, in
/// radians.
const CARRY_TURN: f32 = 60.0 * std::f32::consts::PI / 180.0;

impl Fighter {
    /// How many arrows a Volley looses.
    pub(super) fn volley_arrows(&self, events: &mut Vec<Event>) -> usize {
        if !self.has(Twist::FullQuiver) {
            return VOLLEY_ARROWS;
        }
        self.tell(Twist::FullQuiver, None, events);
        FULL_QUIVER
    }

    /// Stillness: `shot`, if it is the first arrow to leave the hand since
    /// the player has stood still for [`STEADY_TIME`], is a piercing one.
    /// The next has to be stood still for again.
    pub(super) fn still_arrow(&mut self, shot: &mut Shot, events: &mut Vec<Event>) {
        if shot.kind != ShotKind::Arrow
            || self.knack.stood < STEADY_TIME
            || !self.has(Twist::Stillness)
        {
            return;
        }
        self.knack.stood = 0.0;
        self.pierces = self.pierces.wrapping_add(1).max(1);
        shot.pierce = self.pierces;
        shot.damage *= 1.0 + STILL_SHARE;
        self.tell(Twist::Stillness, None, events);
    }
}

impl Combat {
    /// Carry Through: whether `shot`, an arrow that has just struck the
    /// enemy at `index`, was the death of it and flies on. If there is
    /// another before it, no more than [`CARRY_TURN`] off its way and in
    /// plain sight, it is into the nearest that it does.
    pub(super) fn carries_through(
        &self,
        grid: &impl TileGrid,
        shot: &mut Shot,
        index: usize,
        events: &mut Vec<Event>,
    ) -> bool {
        let e = &self.enemies[index];
        if shot.kind != ShotKind::Arrow
            || shot.unbidden
            || e.is_alive()
            || !self.fighter.has(Twist::CarryThrough)
        {
            return false;
        }
        self.fighter.tell(Twist::CarryThrough, Some(e.pos), events);
        shot.passed = true;
        let way = |e: &Enemy| (e.pos - shot.pos).normalize_or_zero();
        let next = self
            .enemies
            .iter()
            .filter(|e| e.is_alive() && !e.is_beyond_harm())
            .filter(|e| way(e).dot(shot.dir) >= CARRY_TURN.cos())
            .filter(|e| line_of_sight(grid, shot.pos, e.pos))
            .min_by(|a, b| {
                let far = |e: &Enemy| e.pos.distance(shot.pos);
                far(a).total_cmp(&far(b))
            });
        if let Some(e) = next {
            shot.dir = way(e);
        }
        true
    }

    /// Through and Through: what the damage of `shot` is multiplied by as it
    /// strikes, more for every enemy a Piercing Shot has been through.
    pub(super) fn gone_through(&self, shot: &Shot, events: &mut Vec<Event>) -> f32 {
        if shot.skill != Some(Skill::PiercingShot) || !self.fighter.has(Twist::ThroughAndThrough) {
            return 1.0;
        }
        let been = |e: &&Enemy| e.pierced.contains(&shot.pierce);
        let through = self.enemies.iter().filter(been).count();
        if through > 0 {
            let at = Some(shot.pos);
            self.fighter.tell(Twist::ThroughAndThrough, at, events);
        }
        1.0 + THROUGH_SHARE * through as f32
    }
}

#[cfg(test)]
mod tests {
    use super::{
        rules::tests::{DT, HERE, NORTH, fight, foe, go, nearly, told},
        *,
    };
    use crate::poison::Lasting;

    fn shoot() -> Controls {
        Controls::tap(true)
    }
    /// Seconds in which an arrow is drawn, loosed and strikes, and the bow
    /// is ready again.
    const SHOT: f32 = 0.8;

    fn press(skill: Skill) -> Controls {
        Controls {
            skill: Some(skill.def().slot),
            ..Controls::default()
        }
    }

    /// A Ranger with the perks `keys`, both skills and `weapon`, and a
    /// skeleton at each of so many tiles north of them.
    fn hunt(keys: &[&str], weapon: WeaponKind, tiles: &[f32]) -> Combat {
        let mut c = fight(keys, weapon);
        c.fighter
            .learn([Some(Skill::Volley), Some(Skill::PiercingShot)]);
        let stands = |&t: &f32| foe(EnemyKind::Skeleton, HERE + NORTH * t);
        c.enemies = tiles.iter().map(stands).collect();
        c
    }

    /// The health the enemy at `i` has lost.
    fn lost(c: &Combat, i: usize) -> f32 {
        1000.0 - c.enemies[i].health
    }

    #[test]
    fn steady_aim_is_for_an_arrow_into_one_at_full_health() {
        let mut c = hunt(&["steady-aim"], WeaponKind::Bow, &[3.0]);
        go(&mut c, shoot(), SHOT);
        nearly(lost(&c, 0), 13.0);
        go(&mut c, shoot(), SHOT);
        nearly(lost(&c, 0), 23.0);
        // A bolt has no part in it.
        let mut c = hunt(&["steady-aim"], WeaponKind::Wand, &[3.0]);
        go(&mut c, shoot(), SHOT);
        nearly(lost(&c, 0), 10.0);
    }

    #[test]
    fn fleet_foot_s_dodge_goes_into_the_next_hit_and_no_other() {
        let mut c = hunt(&["fleet-foot"], WeaponKind::Bow, &[3.0]);
        let dodge = Controls {
            dodge: true,
            ..Controls::default()
        };
        let events = go(&mut c, dodge, 0.5);
        assert_eq!(told(&events, "fleet-foot"), 1);
        go(&mut c, shoot(), SHOT);
        nearly(lost(&c, 0), 12.0);
        go(&mut c, shoot(), SHOT);
        nearly(lost(&c, 0), 22.0);
        // Of a Volley's three arrows it is the first to strike that has it.
        let mut c = hunt(&["fleet-foot"], WeaponKind::Bow, &[1.2]);
        go(&mut c, dodge, 0.5);
        go(&mut c, press(Skill::Volley), SHOT);
        nearly(lost(&c, 0), 32.0);
    }

    #[test]
    fn quick_draw_quickens_for_a_kill_and_not_for_a_hit() {
        let mut c = hunt(&["quick-draw"], WeaponKind::Bow, &[3.0]);
        let events = go(&mut c, shoot(), SHOT);
        assert_eq!((told(&events, "quick-draw"), c.fighter.haste()), (0, 1.0));
        c.enemies[0].health = 5.0;
        let events = go(&mut c, shoot(), SHOT);
        assert_eq!((told(&events, "quick-draw"), c.fighter.haste()), (1, 1.25));
        go(&mut c, Controls::default(), 2.0);
        assert_eq!(c.fighter.haste(), 1.0);
    }

    #[test]
    fn long_wind_gives_an_arrow_s_stamina_back_off_the_staggered_alone() {
        // The stamina there is after `controls`, against what there would
        // be without the perk.
        let back = |controls: Controls, reeling: bool| {
            let after = |keys: &[&str]| {
                let mut c = hunt(keys, WeaponKind::Bow, &[1.2]);
                c.fighter.stamina = 40.0;
                if reeling {
                    c.enemies[0].mind = Mind::Staggered {
                        t: 0.0,
                        length: 100.0,
                    };
                }
                go(&mut c, controls, 0.6);
                c.fighter.stamina
            };
            after(&["long-wind"]) - after(&[])
        };
        nearly(back(shoot(), true), ARROW_COST);
        nearly(back(shoot(), false), 0.0);
        // All three of a Volley's arrows strike, and it still cost more
        // than it gave.
        nearly(back(press(Skill::Volley), true), ARROW_COST);
    }

    #[test]
    fn barbed_arrows_bleed_and_bolts_and_blades_do_not() {
        for (weapon, bleeds) in [
            (WeaponKind::Bow, true),
            (WeaponKind::Wand, false),
            (WeaponKind::Sword, false),
        ] {
            let mut c = hunt(&["barbed-arrows"], weapon, &[0.9]);
            let events = go(&mut c, shoot(), SHOT);
            assert!(lost(&c, 0) > 0.0);
            let on = c.enemies[0].ails.get(Lasting::Bleed);
            assert_eq!(on.is_some(), bleeds, "{weapon:?}");
            assert_eq!(told(&events, "barbed-arrows"), usize::from(bleeds));
        }
    }

    #[test]
    fn an_arrow_that_kills_carries_through_and_one_that_does_not_stops() {
        let shot = |keys: &[&str], health: f32| {
            let mut c = hunt(keys, WeaponKind::Bow, &[2.0, 3.5]);
            c.enemies[0].health = health;
            let events = go(&mut c, shoot(), SHOT);
            (lost(&c, 1), told(&events, "carry-through"), c)
        };
        let (through, times, mut c) = shot(&["carry-through"], 5.0);
        nearly(through, 10.0);
        assert_eq!((times, c.fighter.knack.streak), (1, 2));
        assert_eq!(shot(&["carry-through"], 50.0).0, 0.0);
        // It turns aside for one near its way, and not for one behind it.
        for (aside, dealt) in [(Vec2::X * 1.5, 10.0), (Vec2::X * 1.5 - NORTH * 2.0, 0.0)] {
            let mut c = hunt(&["carry-through"], WeaponKind::Bow, &[2.0, 3.5]);
            c.enemies[0].health = 5.0;
            c.enemies[1].pos += aside;
            go(&mut c, shoot(), SHOT);
            nearly(lost(&c, 1), dealt);
        }
        assert_eq!(shot(&[], 5.0).0, 0.0);
        // Spent on a wall past the one it killed, it was no miss.
        c.enemies[1].health = 5.0;
        go(&mut c, shoot(), SHOT);
        assert!(c.shots.is_empty());
        assert_eq!(c.fighter.knack.streak, 3);
    }

    #[test]
    fn pinning_shot_chills_with_arrows_alone() {
        for (weapon, chills) in [(WeaponKind::Bow, true), (WeaponKind::Wand, false)] {
            let mut c = hunt(&["pinning-shot"], weapon, &[1.2]);
            let events = go(&mut c, shoot(), 0.5);
            assert!(lost(&c, 0) > 0.0);
            assert_eq!(c.enemies[0].chilled > 0.0, chills, "{weapon:?}");
            assert_eq!(told(&events, "pinning-shot"), usize::from(chills));
        }
        let mut c = hunt(&["pinning-shot"], WeaponKind::Bow, &[1.2]);
        go(&mut c, shoot(), 0.5 + 1.5);
        assert_eq!(c.enemies[0].chilled, 0.0);
    }

    #[test]
    fn quarry_marks_only_the_big_and_the_whole() {
        for (elite, health, marks) in [
            (true, 1000.0, true),
            (true, 900.0, false),
            (false, 1000.0, false),
        ] {
            let mut c = hunt(&["quarry"], WeaponKind::Bow, &[3.0]);
            (c.enemies[0].elite, c.enemies[0].health) = (elite, health);
            let events = go(&mut c, shoot(), SHOT);
            assert_eq!(c.enemies[0].is_marked(), marks, "{elite} {health}");
            assert_eq!(told(&events, "quarry"), usize::from(marks));
        }
    }

    #[test]
    fn full_quiver_is_five_arrows_of_a_volley_and_one_of_the_bow() {
        let loosed = |keys: &[&str], controls: Controls| {
            let mut c = hunt(keys, WeaponKind::Bow, &[]);
            let events = go(&mut c, controls, 0.5);
            assert_eq!(c.shots.len(), shots(&events));
            // As many to the one side as to the other.
            assert!(c.shots.iter().map(|s| s.dir.x).sum::<f32>().abs() < 1e-4);
            (c.shots.len(), told(&events, "full-quiver"))
        };
        let volley = press(Skill::Volley);
        assert_eq!(loosed(&["full-quiver"], volley), (FULL_QUIVER, 1));
        assert_eq!(loosed(&["full-quiver"], shoot()), (1, 0));
        assert_eq!(loosed(&[], volley), (VOLLEY_ARROWS, 0));
    }

    fn shots(events: &[Event]) -> usize {
        let fired = |e: &&Event| matches!(e, Event::ShotFired { .. });
        events.iter().filter(fired).count()
    }

    #[test]
    fn a_piercing_shot_is_harder_for_each_it_has_been_through() {
        let struck = |keys: &[&str]| {
            let mut c = hunt(keys, WeaponKind::Bow, &[1.5, 3.0, 4.5]);
            let events = go(&mut c, press(Skill::PiercingShot), 1.5);
            let told = told(&events, "through-and-through");
            ([0, 1, 2].map(|i| lost(&c, i)), told)
        };
        assert_eq!(struck(&["through-and-through"]), ([20.0, 30.0, 40.0], 2));
        assert_eq!(struck(&[]), ([20.0; 3], 0));
    }

    #[test]
    fn stillness_gives_one_arrow_for_each_time_stood_still() {
        let mut c = hunt(&["stillness"], WeaponKind::Bow, &[2.0, 3.5]);
        let still = Controls::default();
        // Not yet stood for long enough.
        go(&mut c, shoot(), SHOT);
        nearly(lost(&c, 1), 0.0);
        go(&mut c, still, 1.0);
        let events = go(&mut c, shoot(), SHOT);
        nearly(lost(&c, 1), 15.0);
        assert_eq!(told(&events, "stillness"), 1);
        // The next is an arrow like any other.
        go(&mut c, shoot(), SHOT);
        nearly(lost(&c, 0), 35.0);
        nearly(lost(&c, 1), 15.0);
        // And a step starts it again.
        go(&mut c, still, 1.5);
        let step = Controls {
            move_dir: Vec2::X,
            ..still
        };
        go(&mut c, step, DT);
        go(&mut c, shoot(), SHOT);
        nearly(lost(&c, 1), 15.0);
    }

    /// A Ranger with `keys` who dodges a skeleton's blow from the east.
    fn slips(keys: &[&str], weapon: WeaponKind) -> (Combat, Vec<Event>) {
        let mut c = hunt(keys, weapon, &[]);
        let mut e = foe(EnemyKind::Skeleton, HERE + Vec2::X * 0.9);
        e.face(-Vec2::X);
        e.stats.windup = 0.05;
        e.mind = Mind::WindingUp { t: 0.0 };
        c.enemies.push(e);
        let dodge = Controls {
            dodge: true,
            ..Controls::default()
        };
        let events = go(&mut c, dodge, 1.0);
        assert!(events.contains(&Event::Evaded));
        (c, events)
    }

    #[test]
    fn skirmisher_answers_a_blow_dodged_with_an_arrow_at_whoever_struck() {
        let (c, events) = slips(&["skirmisher"], WeaponKind::Bow);
        assert_eq!((told(&events, "skirmisher"), shots(&events)), (1, 1));
        nearly(lost(&c, 0), 10.0);
        // It costs what the dodge did and no more, and has no bow to loose
        // from with a blade in hand.
        let (_, events) = slips(&["skirmisher"], WeaponKind::Sword);
        assert_eq!((told(&events, "skirmisher"), shots(&events)), (0, 0));
        // A dodge with nothing to dodge looses nothing.
        let mut c = hunt(&["skirmisher"], WeaponKind::Bow, &[3.0]);
        let dodge = Controls {
            dodge: true,
            ..Controls::default()
        };
        assert_eq!(shots(&go(&mut c, dodge, 1.0)), 0);
    }

    #[test]
    fn an_arrow_a_rule_looses_sets_off_no_other() {
        let keys = ["skirmisher", "barbed-arrows", "pinning-shot"];
        let (mut c, events) = slips(&keys, WeaponKind::Bow);
        nearly(lost(&c, 0), 10.0);
        assert_eq!(told(&events, "barbed-arrows"), 0);
        assert_eq!(c.enemies[0].ails.get(Lasting::Bleed), None);
        assert_eq!(c.enemies[0].chilled, 0.0);
        // The player's own does.
        c.enemies[0].pos = HERE + NORTH * 2.0;
        let events = go(&mut c, shoot(), SHOT);
        assert_eq!(told(&events, "barbed-arrows"), 1);
    }

    #[test]
    fn an_arrow_a_rule_looses_spends_nothing_of_the_player_s_own() {
        // Fleet Foot's edge from the dodge is still there for their next.
        let (c, _) = slips(&["skirmisher", "fleet-foot"], WeaponKind::Bow);
        nearly(lost(&c, 0), 10.0);
        nearly(c.fighter.knack.edge, 0.2);
        assert_eq!(c.fighter.knack.streak, 0);
        // And one that kills does not fly on.
        let mut c = hunt(&["carry-through"], WeaponKind::Bow, &[2.0, 3.5]);
        c.enemies[0].health = 1.0;
        let open = crate::grid::AsciiGrid::new(&["............."; 13]);
        let mut shot = c.shot_along(&open, ShotKind::Arrow, HERE, NORTH);
        shot.unbidden = true;
        c.shots.push(shot);
        let events = go(&mut c, Controls::default(), SHOT);
        assert_eq!(told(&events, "carry-through"), 0);
        let up: Vec<_> = c.enemies.iter().filter(|e| e.is_alive()).collect();
        assert_eq!((up.len(), up[0].health), (1, 1000.0));
    }

    #[test]
    fn stillness_is_for_the_middle_arrow_of_a_volley() {
        let mut c = hunt(&["stillness"], WeaponKind::Bow, &[2.0, 3.5]);
        go(&mut c, Controls::default(), STEADY_TIME + 0.1);
        go(&mut c, press(Skill::Volley), 1.0);
        nearly(lost(&c, 1), 15.0);
    }
}
