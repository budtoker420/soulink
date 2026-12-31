//! What the Mage's passives change in the fight that no row of data can say
//! (spec 4.6, [`Twist`]), with the tests of all of them.

use super::{rules::Deed, *};

/// Glass Skin: the share of a blow paid in mana, a point for a point.
pub const GLASS_SHARE: f32 = 1.0 / 3.0;
/// Echo: one bolt in this many comes twice, and seconds before the second.
pub const ECHO_EVERY: u32 = 5;
const ECHO_DELAY: f32 = 0.12;
/// Afterimage: what Blink leaves, as a share of a Nova.
pub const AFTERIMAGE_SHARE: f32 = 1.0 / 3.0;
/// Overchannel: the share more a spell deals with no mana left, and less of
/// it the more there is.
pub const OVERCHANNEL_SHARE: f32 = 0.3;
/// Still Waters: how many times as wide a bolt's blast is.
pub const STILL_SPLASH: f32 = 2.0;

impl Fighter {
    /// Pays for a bolt as its cast begins: nothing while attacks are free or
    /// a skill has left some free ([`rules::Does::Free`]), otherwise mana,
    /// and with too little of that, by Overchannel, as much health, but
    /// never the last of it, or else by Red Tithe ([`Fighter::pay_mana`]).
    /// `false` if there is nothing to pay with.
    pub(super) fn pay_for_bolt(&mut self, events: &mut Vec<Event>) -> bool {
        let cost = self.weapon.mana_cost;
        if self.attacks_are_free() {
        } else if self.knack.free > 0 {
            self.knack.free -= 1;
        } else if self.mana < cost && self.has(Twist::Overchannel) {
            self.health = (self.health - cost).max(self.health.min(1.0));
            self.tell(Twist::Overchannel, None, events);
        } else {
            return self.pay_mana(cost, events);
        }
        true
    }

    /// Overchannel: the share more that magic deals for the mana gone.
    pub(super) fn overchannelled(&self, how: Hit) -> f32 {
        let magic = matches!(how, Hit::Shot | Hit::Blast) && self.weapon.attack == Attack::Magic;
        if magic && self.has(Twist::Overchannel) {
            OVERCHANNEL_SHARE * (1.0 - self.mana / self.max_mana.max(1.0)).clamp(0.0, 1.0)
        } else {
            0.0
        }
    }

    /// Counts a bolt just cast. With Echo every [`ECHO_EVERY`]th is followed
    /// by another, for nothing.
    pub(super) fn echo(&mut self, events: &mut Vec<Event>) {
        self.knack.casts = self.knack.casts.wrapping_add(1);
        if !self.knack.casts.is_multiple_of(ECHO_EVERY) || !self.has(Twist::Echo) {
            return;
        }
        self.tell(Twist::Echo, None, events);
        self.knack.deeds.push(Deed {
            does: rules::Does::Loose,
            at: None,
            // Whichever way the player then looks.
            dir: Vec2::ZERO,
            delay: ECHO_DELAY,
        });
    }

    /// Still Waters: a bolt loosed by one who has stood still for
    /// [`STEADY_TIME`] has a wider blast, if it has one.
    pub(super) fn still_bolt(&self, shot: &mut Shot, events: &mut Vec<Event>) {
        if shot.kind == ShotKind::Bolt
            && shot.splash > 0.0
            && self.still >= STEADY_TIME
            && self.has(Twist::StillWaters)
        {
            shot.splash *= STILL_SPLASH;
            self.tell(Twist::StillWaters, None, events);
        }
    }

    /// Glass Skin: a blow is about to cost `damage`, and [`GLASS_SHARE`] of
    /// it is paid in mana, while there is any. Returns what is left to pay
    /// in health.
    pub(super) fn glass_skin(&mut self, damage: f32, events: &mut Vec<Event>) -> f32 {
        let paid = (damage * GLASS_SHARE).min(self.mana);
        if paid <= 0.0 || !self.has(Twist::GlassSkin) {
            return damage;
        }
        self.mana -= paid;
        self.tell(Twist::GlassSkin, None, events);
        damage - paid
    }
}

impl Combat {
    /// Afterimage: a Blink from `from` leaves a weaker Nova there.
    pub(super) fn leave_afterimage(
        &mut self,
        grid: &impl TileGrid,
        from: Vec2,
        events: &mut Vec<Event>,
    ) {
        if !self.fighter.has(Twist::Afterimage) {
            return;
        }
        self.fighter.tell(Twist::Afterimage, Some(from), events);
        let damage = self.fighter.weapon_for(NOVA_CASTING) * AFTERIMAGE_SHARE;
        self.blast(grid, from, NOVA_RADIUS, damage, events);
    }
}

#[cfg(test)]
mod tests {
    use super::{
        rules::tests::{DT, HERE, NORTH, fight, foe, go, nearly, told},
        *,
    };

    fn cast() -> Controls {
        Controls::tap(true)
    }
    /// Seconds in which a bolt is cast and strikes, and the weapon is ready
    /// again.
    const BOLT: f32 = 0.9;

    fn press(skill: Skill) -> Controls {
        Controls {
            skill: Some(skill.def().slot),
            ..Controls::default()
        }
    }

    /// A Mage with the perks `keys`, both skills and `weapon`, whose mana
    /// does not come back, and a skeleton at each of `at` from them.
    fn study(keys: &[&str], weapon: WeaponKind, at: &[Vec2]) -> Combat {
        let mut c = fight(keys, weapon);
        c.fighter.learn([Some(Skill::Nova), Some(Skill::Blink)]);
        c.fighter.mana_regen = 0.0;
        let stands = |&off: &Vec2| foe(EnemyKind::Skeleton, HERE + off);
        c.enemies = at.iter().map(stands).collect();
        c
    }

    /// The health the enemy at `i` has lost.
    fn lost(c: &Combat, i: usize) -> f32 {
        1000.0 - c.enemies[i].health
    }

    fn shots(events: &[Event]) -> usize {
        let fired = |e: &&Event| matches!(e, Event::ShotFired { .. });
        events.iter().filter(fired).count()
    }

    #[test]
    fn a_deep_well_is_for_spells_and_only_while_it_is_full() {
        for (weapon, mana, want) in [
            (WeaponKind::Staff, 100.0, 11.5),
            (WeaponKind::Staff, 80.0, 10.0),
            (WeaponKind::Bow, 100.0, 10.0),
        ] {
            let mut c = study(&["deep-well"], weapon, &[NORTH * 3.0]);
            c.fighter.mana = mana;
            go(&mut c, cast(), BOLT);
            nearly(lost(&c, 0), want);
        }
        // A Nova is a spell.
        let mut c = study(&["deep-well"], WeaponKind::Staff, &[NORTH]);
        go(&mut c, press(Skill::Nova), 0.5);
        nearly(lost(&c, 0), 1.15 * c.fighter.weapon_for(NOVA_CASTING));
    }

    #[test]
    fn quick_tongue_quickens_for_a_kill_by_magic() {
        for (weapon, controls, health, quick) in [
            (WeaponKind::Wand, cast(), 5.0, 0.2),
            (WeaponKind::Wand, cast(), 50.0, 0.0),
            (WeaponKind::Wand, press(Skill::Nova), 5.0, 0.2),
            (WeaponKind::Bow, cast(), 5.0, 0.0),
        ] {
            let mut c = study(&["quick-tongue"], weapon, &[NORTH]);
            c.enemies[0].health = health;
            let events = go(&mut c, controls, 0.6);
            assert_eq!(c.fighter.knack.quick, quick, "{weapon:?} {health}");
            assert_eq!(told(&events, "quick-tongue"), usize::from(quick > 0.0));
        }
    }

    #[test]
    fn wellspring_gives_mana_once_for_a_blow_dodged() {
        let mut c = study(&["wellspring"], WeaponKind::Staff, &[]);
        c.fighter.mana = 20.0;
        let mut events = Vec::new();
        c.fighter.receive(5.0, NORTH, NORTH, &mut events);
        assert_eq!(c.fighter.mana, 20.0, "that one landed");
        let dodge = Controls {
            dodge: true,
            ..Controls::default()
        };
        go(&mut c, dodge, DT);
        for _ in 0..2 {
            c.fighter.receive(5.0, NORTH, NORTH, &mut events);
        }
        assert_eq!(c.fighter.mana, 30.0);
        assert_eq!(told(&events, "wellspring"), 1);
    }

    #[test]
    fn arcane_mastery_chills_what_a_bolt_strikes_and_not_what_its_blast_does() {
        let near = NORTH * 2.0 + Vec2::X * 0.9;
        let mut c = study(&["arcane-mastery"], WeaponKind::Staff, &[NORTH * 2.0, near]);
        let events = go(&mut c, cast(), BOLT);
        assert!(lost(&c, 1) > 0.0, "the blast reached it");
        assert!(c.enemies[0].chilled > 1.0 && c.enemies[1].chilled == 0.0);
        assert_eq!(told(&events, "arcane-mastery"), 1);
        // An arrow is no bolt.
        let mut c = study(&["arcane-mastery"], WeaponKind::Bow, &[NORTH * 2.0]);
        go(&mut c, cast(), BOLT);
        assert_eq!((c.enemies[0].chilled, lost(&c, 0)), (0.0, 10.0));
    }

    #[test]
    fn shatter_bursts_the_chilled_as_they_die_and_no_one_else() {
        for (chilled, health, bursts) in [(5.0, 5.0, true), (0.0, 5.0, false), (5.0, 50.0, false)] {
            let near = NORTH * 2.0 + Vec2::X * 1.2;
            let mut c = study(&["shatter"], WeaponKind::Wand, &[NORTH * 2.0, near]);
            (c.enemies[0].chilled, c.enemies[0].health) = (chilled, health);
            let events = go(&mut c, cast(), 0.6);
            let dealt = if bursts {
                c.fighter.weapon_for(0.6)
            } else {
                0.0
            };
            nearly(lost(&c, 1), dealt);
            assert_eq!(told(&events, "shatter"), usize::from(bursts));
        }
    }

    #[test]
    fn glass_skin_pays_a_third_in_mana_while_there_is_any() {
        for (keys, mana, want) in [
            (["glass-skin"].as_slice(), 100.0, (180.0, 90.0)),
            (&["glass-skin"], 4.0, (174.0, 0.0)),
            (&["glass-skin"], 0.0, (170.0, 0.0)),
            (&[], 100.0, (170.0, 100.0)),
        ] {
            let mut f = study(keys, WeaponKind::Staff, &[]).fighter;
            f.mana = mana;
            let mut events = Vec::new();
            f.receive(30.0, NORTH, NORTH, &mut events);
            nearly(f.health, want.0);
            nearly(f.mana, want.1);
            let paid = usize::from(want.1 < mana);
            assert_eq!(told(&events, "glass-skin"), paid);
        }
    }

    #[test]
    fn every_fifth_bolt_comes_twice_for_nothing() {
        let mut c = study(&["echo"], WeaponKind::Wand, &[NORTH * 2.0]);
        let cost = c.fighter.weapon.mana_cost;
        for n in 1..=10 {
            let events = go(&mut c, cast(), 0.6);
            let twice = usize::from(n % 5 == 0);
            assert_eq!(
                (shots(&events), told(&events, "echo")),
                (1 + twice, twice),
                "bolt {n}"
            );
        }
        nearly(lost(&c, 0), 12.0 * 10.0);
        nearly(c.fighter.mana, 100.0 - 10.0 * cost);
        let mut c = study(&[], WeaponKind::Wand, &[]);
        let all: usize = (0..5).map(|_| shots(&go(&mut c, cast(), 0.6))).sum();
        assert_eq!(all, 5);
    }

    #[test]
    fn overchannel_pays_in_health_once_the_mana_is_gone_and_never_the_last_of_it() {
        let dry = |events: &[Event]| events.contains(&Event::OutOfMana);
        let mut c = study(&["overchannel"], WeaponKind::Staff, &[]);
        let cost = c.fighter.weapon.mana_cost;
        let events = go(&mut c, cast(), BOLT);
        assert_eq!((told(&events, "overchannel"), c.fighter.health), (0, 200.0));
        c.fighter.mana = 1.0;
        let events = go(&mut c, cast(), BOLT);
        assert_eq!((told(&events, "overchannel"), shots(&events)), (1, 1));
        assert!(!dry(&events));
        nearly(c.fighter.health, 200.0 - cost);
        nearly(c.fighter.mana, 1.0);
        c.fighter.health = 3.0;
        assert_eq!(shots(&go(&mut c, cast(), BOLT)), 1);
        assert_eq!(c.fighter.health, 1.0);
        // Anyone else's is a dry cast.
        let mut c = study(&[], WeaponKind::Staff, &[]);
        c.fighter.mana = 1.0;
        let events = go(&mut c, cast(), BOLT);
        assert!(dry(&events) && shots(&events) == 0);
        assert_eq!(c.fighter.health, 200.0);
    }

    #[test]
    fn overchannel_makes_spells_harder_for_the_mana_gone() {
        let mut c = study(&["overchannel"], WeaponKind::Wand, &[]);
        for (mana, share) in [(100.0, 0.0), (50.0, 0.15), (0.0, 0.3)] {
            c.fighter.mana = mana;
            nearly(c.fighter.overchannelled(Hit::Shot), share);
            nearly(c.fighter.overchannelled(Hit::Blast), share);
            nearly(c.fighter.overchannelled(Hit::Swing(Stroke::Finisher)), 0.0);
        }
        // Which a bolt then deals.
        let mut c = study(&["overchannel"], WeaponKind::Wand, &[NORTH * 2.0]);
        c.fighter.mana = c.fighter.weapon.mana_cost;
        go(&mut c, cast(), 0.4);
        assert!(lost(&c, 0) > 12.0);
    }

    #[test]
    fn afterimage_leaves_a_third_of_a_nova_where_the_blink_began() {
        // One beside where it begins, and one beside where it ends.
        let at = [-NORTH, NORTH * 4.0 + Vec2::X * 1.5];
        let mut c = study(&["afterimage"], WeaponKind::Staff, &at);
        let events = go(&mut c, press(Skill::Blink), 0.2);
        nearly(
            lost(&c, 0),
            c.fighter.weapon_for(NOVA_CASTING) * AFTERIMAGE_SHARE,
        );
        nearly(lost(&c, 1), 0.0);
        assert_eq!(told(&events, "afterimage"), 1);
        // Not for a Nova, nor for one without it.
        let mut c = study(&["afterimage"], WeaponKind::Staff, &at);
        let events = go(&mut c, press(Skill::Nova), 0.5);
        nearly(lost(&c, 0), c.fighter.weapon_for(NOVA_CASTING));
        assert_eq!(told(&events, "afterimage"), 0);
        let mut c = study(&[], WeaponKind::Staff, &at);
        go(&mut c, press(Skill::Blink), 0.2);
        nearly(lost(&c, 0), 0.0);
    }

    #[test]
    fn deep_freeze_chills_all_and_staggers_those_chilled_before() {
        let mut c = study(&["deep-freeze"], WeaponKind::Staff, &[NORTH, -NORTH]);
        c.enemies[1].chilled = 2.0;
        let nova = press(Skill::Nova);
        let events = go(&mut c, nova, 0.4);
        assert!(!c.enemies[0].is_staggered() && c.enemies[1].is_staggered());
        assert!(c.enemies.iter().all(|e| e.chilled > 3.8));
        // The one is newly chilled, and the other staggered.
        assert_eq!(told(&events, "deep-freeze"), 2);
        c.fighter.cooldowns = [0.0; SLOTS];
        go(&mut c, Controls::default(), 0.5);
        go(&mut c, nova, 0.4);
        assert!(c.enemies[0].is_staggered());
        // A bolt is no Nova.
        let mut c = study(&["deep-freeze"], WeaponKind::Staff, &[NORTH]);
        c.enemies[0].chilled = 2.0;
        go(&mut c, cast(), 0.6);
        assert!(lost(&c, 0) > 0.0 && !c.enemies[0].is_staggered());
        assert!(c.enemies[0].chilled < 2.0);
    }

    #[test]
    fn spellstorm_s_three_bolts_cost_no_mana_and_the_fourth_does() {
        let mut c = study(&["spellstorm"], WeaponKind::Staff, &[]);
        let cost = c.fighter.weapon.mana_cost;
        go(&mut c, cast(), BOLT);
        nearly(c.fighter.mana, 100.0 - cost);
        let events = go(&mut c, press(Skill::Blink), 0.3);
        assert_eq!(told(&events, "spellstorm"), 2);
        // Quicker too: put that aside, to count them one at a time.
        assert_eq!(c.fighter.knack.quick, 0.25);
        c.fighter.knack.quick = 0.0;
        // Free with nothing to pay with, too.
        c.fighter.mana = 1.0;
        for _ in 0..3 {
            assert_eq!(shots(&go(&mut c, cast(), BOLT)), 1);
            nearly(c.fighter.mana, 1.0);
        }
        assert_eq!(shots(&go(&mut c, cast(), BOLT)), 0);
    }

    #[test]
    fn still_waters_widen_a_blast_for_as_long_as_the_mage_stands() {
        // Clear of a staff's blast, and well inside one twice as wide.
        let aside = NORTH * 2.0 + Vec2::X * 1.75;
        let mut c = study(&["still-waters"], WeaponKind::Staff, &[NORTH * 2.0, aside]);
        go(&mut c, cast(), BOLT);
        nearly(lost(&c, 1), 0.0);
        go(&mut c, Controls::default(), 0.7);
        for n in 1..=2 {
            let events = go(&mut c, cast(), BOLT);
            assert_eq!(told(&events, "still-waters"), 1);
            nearly(lost(&c, 1), n as f32 * 10.0 * SPLASH_SHARE);
            c.enemies[1].pos = HERE + aside;
            c.enemies[0].pos = HERE + NORTH * 2.0;
        }
        let step = Controls {
            move_dir: Vec2::X,
            ..Controls::default()
        };
        go(&mut c, step, DT);
        assert_eq!(told(&go(&mut c, cast(), BOLT), "still-waters"), 0);
        nearly(lost(&c, 1), 2.0 * 10.0 * SPLASH_SHARE);
    }
}
