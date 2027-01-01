//! The relic weapons. Open Vein's doses are in [`crate::poison`], and
//! Tollkeeper's coin in [`crate::purse`].

use super::super::rules::{Deed, Does, Twist};
use super::super::*;
use crate::relics::Relic;

/// The share of its damage an arrow of Homeward's strikes with on its way
/// back.
pub const HOMEWARD_SHARE: f32 = 0.2;
/// Tiles past where the player stood that it will fly to reach them.
const HOMEWARD_SPARE: f32 = 6.0;

/// The share of its damage a bolt of Twinspite's strikes with, and the share
/// each half of it then does; how far a half flies and looks for someone, in
/// tiles; and how wide it goes when there is no one, in radians.
pub const TWIN_FIRST: f32 = 0.9;
pub const TWIN_HALF: f32 = 0.25;
pub const TWIN_RANGE: f32 = 5.0;
const TWIN_SPREAD: f32 = 0.7;

/// Thirdfall: which blow in a row lands twice, the share of their damage the
/// others deal, and how many seconds after the first time the second is.
pub const THIRDFALL_EVERY: u32 = 3;
pub const THIRDFALL_OTHERS: f32 = 0.9;
pub const THIRDFALL_AFTER: f32 = 0.2;

impl Shot {
    /// Turns it to where the player now is. Returns whether it has reached
    /// them, and is back in the quiver.
    pub(in crate::combat) fn steer_home(&mut self, player_pos: Vec2) -> bool {
        let way = player_pos - self.pos;
        self.dir = way.normalize_or(self.dir);
        way.length() <= player::RADIUS + SHOT_RADIUS
    }
}

impl Fighter {
    /// What the damage of `shot` is multiplied by for having yet to split.
    pub(in crate::combat) fn unsplit(&self, shot: &Shot) -> f32 {
        if self.splits(shot) { TWIN_FIRST } else { 1.0 }
    }

    fn splits(&self, shot: &Shot) -> bool {
        shot.kind == ShotKind::Bolt && !shot.unbidden && self.has(Twist::Relic(Relic::Twinspite))
    }

    /// Whether what lands now is only part of a shot, an arrow of Homeward's
    /// on its way back or half a bolt of Twinspite's: magic on hit goes with
    /// the whole one alone.
    /// shortcut: a whole bolt a passive looses beside Twinspite goes without
    /// too, until a shot can say what share of one it is.
    pub(in crate::combat) fn strikes_in_part(&self) -> bool {
        let parts = [Relic::Homeward, Relic::Twinspite];
        self.knack.hushed && parts.into_iter().any(|r| self.has(Twist::Relic(r)))
    }

    /// Thirdfall: `blow` as a swing about to land strikes with it. The third
    /// leaves the shove to the second time it lands, or it would find nobody
    /// there; the others deal less.
    pub(in crate::combat) fn thirds(&self, mut blow: Blow) -> Blow {
        if self.has(Twist::Relic(Relic::Thirdfall)) {
            if (self.knack.streak + 1).is_multiple_of(THIRDFALL_EVERY) {
                blow.knockback = 0.0;
            } else {
                blow.damage *= THIRDFALL_OTHERS;
            }
        }
        blow
    }

    /// Thirdfall: a swing has just landed, `arc` radians either side of
    /// `forward`. If it is the third in a row, it will again.
    pub(in crate::combat) fn falls_again(&mut self, blow: Blow, arc: f32, forward: Vec2) {
        if self.has(Twist::Relic(Relic::Thirdfall))
            && self.knack.streak.is_multiple_of(THIRDFALL_EVERY)
        {
            self.knack.deeds.push(Deed {
                does: Does::Fall(blow, arc),
                at: None,
                dir: forward,
                delay: THIRDFALL_AFTER,
            });
        }
    }
}

impl Combat {
    /// The flight of `shot` is over, `from` where it would turn. Homeward
    /// has an arrow of the player's own fly back to them, through everyone
    /// in its way, those it struck on the way out as well. Returns whether
    /// it does.
    pub(in crate::combat) fn turns_home(
        &mut self,
        shot: &mut Shot,
        from: Vec2,
        player_pos: Vec2,
        events: &mut Vec<Event>,
    ) -> bool {
        let twist = Twist::Relic(Relic::Homeward);
        if shot.kind != ShotKind::Arrow
            || shot.side != Side::Player
            || shot.unbidden
            || !self.fighter.has(twist)
        {
            return false;
        }
        self.fighter.pierces = self.fighter.pierces.wrapping_add(1).max(1);
        *shot = Shot {
            homeward: true,
            unbidden: true,
            practised: false,
            passed: false,
            skill: None,
            pierce: self.fighter.pierces,
            pos: from,
            damage: shot.damage * HOMEWARD_SHARE,
            impact: shot.impact * HOMEWARD_SHARE,
            knockback: 0.0,
            splash: 0.0,
            left: from.distance(player_pos) + HOMEWARD_SPARE,
            ..*shot
        };
        self.fighter.tell(twist, Some(from), events);
        true
    }

    /// Twinspite: `shot` has struck the enemy at `index`, and splits. Each
    /// half goes for another enemy near that one and in its plain sight, the
    /// nearest first, or on and aside if there is none. They start clear of
    /// the one struck, which neither can strike.
    pub(in crate::combat) fn split(
        &mut self,
        grid: &impl TileGrid,
        shot: &Shot,
        index: usize,
        events: &mut Vec<Event>,
    ) {
        if !self.fighter.splits(shot) {
            return;
        }
        let Enemy { pos: at, stats, .. } = &self.enemies[index];
        let (at, clear) = (*at, stats.radius + SHOT_RADIUS + 0.05);
        let mut others: Vec<Vec2> = (0..self.enemies.len())
            .filter(|&i| i != index)
            .map(|i| &self.enemies[i])
            .filter(|e| e.is_alive() && !e.is_beyond_harm())
            .filter(|e| e.pos.distance(at) - e.stats.radius <= TWIN_RANGE)
            .filter(|e| line_of_sight(grid, at, e.pos))
            .map(|e| e.pos)
            .collect();
        others.sort_by(|a, b| a.distance(at).total_cmp(&b.distance(at)));
        for (n, turn) in [TWIN_SPREAD, -TWIN_SPREAD].into_iter().enumerate() {
            let aside = Vec2::from_angle(turn).rotate(shot.dir);
            let dir = others
                .get(n)
                .map_or(aside, |to| (to - at).normalize_or(aside));
            let start = at + dir * clear;
            if !line_of_sight(grid, at, start) {
                continue;
            }
            self.shots.push(Shot {
                pos: start,
                prev_pos: start,
                dir,
                damage: shot.damage * TWIN_HALF,
                impact: shot.impact * TWIN_HALF,
                knockback: shot.knockback * TWIN_HALF,
                splash: 0.0,
                left: TWIN_RANGE,
                pierce: 0,
                practised: false,
                skill: None,
                unbidden: true,
                ..*shot
            });
        }
        let twist = Twist::Relic(Relic::Twinspite);
        self.fighter.tell(twist, Some(at), events);
    }
}

#[cfg(test)]
mod tests {
    use super::super::super::rules::tests::{DT, HERE, NORTH, before, fight, foe, go, nearly};
    use super::*;
    use crate::{
        items::{Class, Place, Slot, WeaponKind},
        loot,
        poison::{self, Lasting},
        purse,
        run::Run,
        sigils::Sigil,
        world::World,
    };

    /// A fight with a weapon of 10 damage that has the rules of `relic`.
    fn with(relic: Relic, weapon: WeaponKind) -> Combat {
        let mut c = fight(&[], weapon);
        let rules = relic.rules().map(|r| (Sigil::Relic, r));
        c.fighter.take_rules(rules);
        c
    }

    fn lost(c: &Combat) -> Vec<f32> {
        c.enemies.iter().map(|e| 1000.0 - e.health).collect()
    }

    fn told(events: &[Event]) -> usize {
        let of = |e: &&Event| matches!(e, Event::Perk { sigil, .. } if *sigil == Sigil::Relic);
        events.iter().filter(of).count()
    }

    #[test]
    fn an_arrow_of_homewards_goes_back_through_what_it_hit() {
        let mut c = with(Relic::Homeward, WeaponKind::Bow);
        // The first stops it; the one beside the way home is not in it.
        for pos in [before(4.0), before(5.0), before(2.0) + Vec2::X * 1.5] {
            c.enemies.push(foe(EnemyKind::Skeleton, pos));
        }
        let events = go(&mut c, Controls::tap(true), 2.0);
        let once = lost(&c);
        nearly(once[0], 10.0 * (1.0 + HOMEWARD_SHARE));
        assert_eq!((once[1], once[2]), (0.0, 0.0));
        assert_eq!(told(&events), 1);
        // Caught, and not flying about for good.
        assert!(c.shots.is_empty());
    }

    #[test]
    fn magic_on_hit_goes_with_the_whole_shot_and_not_its_parts() {
        let mut c = with(Relic::Homeward, WeaponKind::Bow);
        c.fighter.gear.runed = 5.0;
        c.enemies.push(foe(EnemyKind::Skeleton, before(4.0)));
        go(&mut c, Controls::tap(true), 2.0);
        nearly(lost(&c)[0], 15.0 + 10.0 * HOMEWARD_SHARE);

        let mut c = with(Relic::Twinspite, WeaponKind::Wand);
        c.fighter.weapon.splash = 0.0;
        c.fighter.gear.runed = 5.0;
        for aside in [Vec2::ZERO, Vec2::X * 1.8] {
            let at = before(3.0) + aside;
            c.enemies.push(foe(EnemyKind::Skeleton, at));
        }
        go(&mut c, Controls::tap(true), 1.5);
        nearly(lost(&c)[0], 10.0 * TWIN_FIRST + 5.0);
        nearly(lost(&c)[1], 10.0 * TWIN_HALF);
    }

    #[test]
    fn a_volley_of_homewards_strikes_once_an_arrow_on_the_way_back() {
        let mut c = with(Relic::Homeward, WeaponKind::Bow);
        c.fighter.learn([Some(Skill::Volley), None]);
        // Against the player, where every arrow finds it, and all of them
        // are in it together as they come back.
        c.enemies.push(foe(EnemyKind::Brute, before(0.8)));
        rules::tests::skill(&mut c, Skill::Volley.def().slot);
        go(&mut c, Controls::default(), 1.0);
        let all = VOLLEY_ARROWS as f32 * 10.0;
        nearly(lost(&c)[0], all * (1.0 + HOMEWARD_SHARE));
        assert!(c.shots.is_empty());
    }

    #[test]
    fn an_arrow_of_homewards_comes_to_where_the_player_has_gone() {
        let mut c = with(Relic::Homeward, WeaponKind::Bow);
        let (g, mut events) = (super::super::super::rules::tests::hall(), Vec::new());
        let mut shot = c.shot_along(&g, ShotKind::Arrow, HERE, NORTH);
        // It meets no one, and turns at the wall.
        shot.left = 50.0;
        c.shots.push(shot);
        // Between that and where the player now stands.
        let gone = HERE + Vec2::X * 4.0;
        c.enemies
            .push(foe(EnemyKind::Skeleton, HERE + Vec2::new(2.0, -2.6)));
        for _ in 0..180 {
            c.tick_shots(&g, gone, NORTH, DT, &mut events);
        }
        nearly(lost(&c)[0], 10.0 * HOMEWARD_SHARE);
        assert!(c.shots.is_empty());
    }

    #[test]
    fn a_bolt_of_twinspites_splits_for_two_others_and_spares_the_first() {
        let mut c = with(Relic::Twinspite, WeaponKind::Wand);
        c.fighter.weapon.splash = 0.0;
        let row = [Vec2::ZERO, Vec2::X * 1.8, Vec2::X * -1.8, Vec2::X * 3.5];
        for aside in row {
            c.enemies
                .push(foe(EnemyKind::Skeleton, before(3.0) + aside));
        }
        let events = go(&mut c, Controls::tap(true), 1.5);
        let lost = lost(&c);
        nearly(lost[0], 10.0 * TWIN_FIRST);
        nearly(lost[1], 10.0 * TWIN_HALF);
        nearly(lost[2], 10.0 * TWIN_HALF);
        // A half does not split again, nor is there a third.
        assert_eq!(lost[3], 0.0);
        assert_eq!(told(&events), 1);
    }

    #[test]
    fn every_third_blow_of_thirdfalls_lands_twice() {
        let mut c = with(Relic::Thirdfall, WeaponKind::Mace);
        c.enemies.push(foe(EnemyKind::Brute, before(1.0)));
        let light = Stroke::Light { step: 0 };
        let blow = |c: &mut Combat| {
            let had = c.enemies[0].health;
            let mut events = rules::tests::swing(c, light);
            events.extend(go(c, Controls::default(), 2.0 * THIRDFALL_AFTER));
            (had - c.enemies[0].health, told(&events))
        };
        let once = 10.0 * light.damage();
        for third in [false, false, true, false, false, true] {
            let (dealt, told) = blow(&mut c);
            nearly(dealt, once * if third { 2.0 } else { THIRDFALL_OTHERS });
            assert_eq!(told, usize::from(third));
        }
        // A blow at the air begins the row again.
        blow(&mut c);
        blow(&mut c);
        let there = std::mem::replace(&mut c.enemies[0].pos, before(5.0));
        blow(&mut c);
        c.enemies[0].pos = there;
        nearly(blow(&mut c).0, once * THIRDFALL_OTHERS);
    }

    #[test]
    fn the_third_of_thirdfalls_lands_twice_on_whoever_it_struck() {
        let heavy = Stroke::Heavy { charge: 0.0 };
        for stroke in [Stroke::Light { step: 1 }, Stroke::Finisher, heavy] {
            for kind in [EnemyKind::Rat, EnemyKind::Skeleton, EnemyKind::Brute] {
                let mut c = with(Relic::Thirdfall, WeaponKind::Warhammer);
                let mut e = foe(kind, HERE);
                e.pos = before(e.stats.radius + player::RADIUS + 0.05);
                // Easily thrown off its footing, and so driven all the way.
                e.poise = 1.0;
                let at = e.pos;
                c.enemies.push(e);
                c.fighter.knack.streak = THIRDFALL_EVERY - 1;
                rules::tests::swing(&mut c, stroke);
                let first = lost(&c)[0];
                go(&mut c, Controls::default(), 2.0 * THIRDFALL_AFTER);
                assert!(lost(&c)[0] > 1.5 * first, "{stroke:?} {kind:?}");
                // It is driven off all the same, if anything drives it.
                let gone = c.enemies[0].pos.distance(at);
                assert_eq!(gone > 0.1, kind != EnemyKind::Brute, "{gone}");
            }
        }
    }

    #[test]
    fn thirdfall_lands_again_on_one_pressed_against_the_players_side() {
        let mut c = with(Relic::Thirdfall, WeaponKind::Warhammer);
        let mut e = foe(EnemyKind::Brute, HERE);
        let side = Vec2::from_angle(1.3).rotate(NORTH);
        e.pos = HERE + side * (e.stats.radius + player::RADIUS + 0.02);
        c.enemies.push(e);
        c.fighter.knack.streak = THIRDFALL_EVERY - 1;
        let once = 10.0 * Stroke::Finisher.damage();
        rules::tests::swing(&mut c, Stroke::Finisher);
        nearly(lost(&c)[0], once);
        go(&mut c, Controls::default(), 2.0 * THIRDFALL_AFTER);
        nearly(lost(&c)[0], 2.0 * once);
    }

    #[test]
    fn thirdfall_lands_no_second_time_on_another_floor() {
        let mut c = with(Relic::Thirdfall, WeaponKind::Warhammer);
        c.fighter.knack.streak = THIRDFALL_EVERY - 1;
        c.enemies.push(foe(EnemyKind::Brute, HERE + NORTH));
        rules::tests::swing(&mut c, Stroke::Finisher);
        c.populate(&crate::run::Run::new(3).generate_floor(), 3);
        c.enemies = vec![foe(EnemyKind::Brute, HERE + NORTH)];
        go(&mut c, Controls::default(), 2.0 * THIRDFALL_AFTER);
        nearly(lost(&c)[0], 0.0);
    }

    #[test]
    fn what_open_vein_opens_never_stops_and_goes_deeper() {
        let deepest = |c: &mut Combat| {
            for _ in 0..20 {
                rules::tests::swing(c, Stroke::Light { step: 0 });
            }
            go(c, Controls::default(), 30.0);
            c.enemies[0].ails.get(Lasting::Bleed).map(|on| on.strength)
        };
        let mut c = with(Relic::OpenVein, WeaponKind::Dagger);
        c.enemies.push(foe(EnemyKind::Brute, before(0.9)));
        let one = rules::BLEED_DOSE * c.fighter.knack.bleed;
        nearly(deepest(&mut c).unwrap(), poison::OPEN_DOSES * one);
        // Off the hand, it closes as any wound does.
        c.fighter.take_rules(std::iter::empty());
        go(&mut c, Controls::default(), 6.0);
        assert!(c.enemies[0].ails.get(Lasting::Bleed).is_none());
    }

    #[test]
    fn tollkeeper_goes_by_the_purse_and_a_blow_spills_it() {
        let mut world = World::with_class(Run::new(1), Class::Barbarian);
        assert_eq!(purse::spilt(&world.character), 0);
        world.character.currency = purse::TOLL_FULL * 4;
        assert_eq!(purse::toll(&world.character), 0.0);
        let (mut rng, mut ids) = (crate::rng::Rng::new(7), crate::items::ItemIds::new());
        let sword = loot::relic(Relic::Tollkeeper, Class::Barbarian, 1, &mut rng, &mut ids);
        let hand = Place::Equipped(Slot::MainHand);
        let _ = world.character.inventory.take(hand);
        assert!(world.character.inventory.restore(hand, sword));
        world.apply_gear();
        nearly(purse::toll(&world.character), purse::TOLL_MOST);
        world.character.currency = purse::TOLL_FULL / 2;
        nearly(purse::toll(&world.character), purse::TOLL_MOST / 2.0);
        let ch = &mut world.character;
        for (held, left) in [(1000, 950), (1, 0), (0, 0)] {
            ch.currency = held;
            assert_eq!(held - purse::spilt(ch), left);
        }

        let mut c = with(Relic::Tollkeeper, WeaponKind::Sword);
        c.enemies.push(foe(EnemyKind::Brute, before(1.0)));
        c.fighter.toll = 0.3;
        rules::tests::swing(&mut c, Stroke::Light { step: 0 });
        nearly(lost(&c)[0], 13.0 * Stroke::Light { step: 0 }.damage());
    }
}
