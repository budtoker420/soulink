//! The relics that are worn and not wielded.

use super::super::{rules::Rule, *};
use crate::{frost, relics::Relic};

/// Mirrorwall: how many times as much stamina a block costs, and the share of
/// it all that a shot's never costs more than: deeper down one arrow would
/// break the guard, and there would be nothing to throw back.
const MIRROR_COST: f32 = 1.5;
const MIRROR_MOST: f32 = 1.0 / 3.0;
/// Winterhem: how many seconds pass before a dodge leaves cold again.
const HEM_EVERY: f32 = 5.0;
/// Red Tithe: the share of maximum health a point of mana costs. A share,
/// since a skill asks for the same mana however deep the run is: on the first
/// floor about a point for a point.
const TITHE: f32 = 0.005;
/// Second Grave: the share of maximum health it leaves.
const GRAVE_HEALTH: f32 = 0.2;

impl Fighter {
    fn wears(&self, relic: Relic) -> bool {
        self.has(Twist::Relic(relic))
    }

    /// Whether `relic` is worn and has waited out its last answer. If so it
    /// answers now, and then waits `seconds`.
    fn answers(&mut self, relic: Relic, seconds: f32) -> bool {
        let own = Rule::Twist(Twist::Relic(relic));
        let mut rules = self.knack.rules.iter_mut();
        let ready = rules.find(|t| t.rule == own && t.wait <= 0.0);
        ready.map(|t| t.wait = seconds).is_some()
    }

    /// Mirrorwall: the stamina a block costs that would cost anyone else
    /// `cost`.
    pub(in crate::combat) fn mirror_cost(&self, cost: f32) -> f32 {
        match self.wears(Relic::Mirrorwall) {
            true if self.shot_at => (cost * MIRROR_COST).min(MIRROR_MOST * self.max_stamina),
            true => cost * MIRROR_COST,
            false => cost,
        }
    }

    /// [`Fighter::receive`], of `shot`.
    pub(crate) fn receive_shot(
        &mut self,
        shot: &Shot,
        facing: Vec2,
        events: &mut Vec<Event>,
    ) -> Outcome {
        self.shot_at = true;
        let outcome = self.receive(shot.damage, -shot.dir, facing, events);
        self.shot_at = false;
        outcome
    }

    /// Mirrorwall: whether a shot met as `outcome` is thrown back. One that
    /// is, is the shield's doing and not a blow of the player's: from here on
    /// it sets off no rule.
    pub(in crate::combat) fn mirrors(&mut self, outcome: Outcome, shot: &mut Shot) -> bool {
        let met = matches!(outcome, Outcome::Blocked | Outcome::Parried);
        let thrown = met && self.wears(Relic::Mirrorwall);
        if thrown {
            shot.unbidden = true;
            self.knack.hushed = true;
        }
        thrown
    }

    /// Whether a guard can be raised with what is in hand and worn: no bow,
    /// staff or wand, and not Hollow Hands.
    pub fn can_guard(&self) -> bool {
        self.is_melee() && !self.wears(Relic::HollowHands)
    }

    /// Hollow Hands: whether the blow arriving now is parried by the dodge
    /// under way: the first to meet it, no later into it than a guard has to
    /// parry.
    pub(in crate::combat) fn dodge_parries(&mut self, events: &mut Vec<Event>) -> bool {
        // The wait is the rest of this dodge's window, and over before the
        // next dodge can start.
        let parries = matches!(self.stance, Stance::Dodging { t, .. } if t <= PARRY_WINDOW + 1e-4)
            && self.answers(Relic::HollowHands, PARRY_WINDOW);
        if parries {
            self.tell(Twist::Relic(Relic::HollowHands), None, events);
        }
        parries
    }

    /// Gravewalkers: whether the player can only walk.
    pub(in crate::combat) fn only_walks(&self) -> bool {
        self.wears(Relic::Gravewalkers)
    }

    /// The stamina a dodge costs.
    pub fn dodge_cost(&self) -> f32 {
        if self.wears(Relic::Winterhem) {
            DODGE_COST * HEM_COST
        } else {
            DODGE_COST
        }
    }

    /// Red Tithe: the health that makes up for the mana short of `cost`, if
    /// it can be spared: never the last point.
    fn tithe(&self, cost: f32) -> Option<f32> {
        let price = (cost - self.mana).max(0.0) * TITHE * self.max_health;
        (self.wears(Relic::RedTithe) && self.health - price >= 1.0).then_some(price)
    }

    /// Whether `cost` mana can be paid, in mana or by Red Tithe.
    pub(in crate::combat) fn affords(&self, cost: f32) -> bool {
        self.mana >= cost || self.tithe(cost).is_some()
    }

    /// Pays `cost` mana, what is short of it by Red Tithe. `false`, and
    /// nothing is paid, if it cannot be.
    pub(in crate::combat) fn pay_mana(&mut self, cost: f32, events: &mut Vec<Event>) -> bool {
        if self.mana >= cost {
            self.mana -= cost;
            return true;
        }
        let Some(price) = self.tithe(cost) else {
            return false;
        };
        self.mana = 0.0;
        self.health -= price;
        self.tell(Twist::Relic(Relic::RedTithe), None, events);
        true
    }

    /// Second Grave: a blow has killed the player, and nothing of their own
    /// kept them up. Once a floor, this does.
    pub(in crate::combat) fn rise_from_grave(&mut self, events: &mut Vec<Event>) {
        if self.wears(Relic::SecondGrave) && !std::mem::replace(&mut self.grave_spent, true) {
            self.health = GRAVE_HEALTH * self.max_health;
            self.tell(Twist::Relic(Relic::SecondGrave), None, events);
            events.push(Event::GraveRefused);
        }
    }
}

impl Combat {
    /// Winterhem: a dodge begun this tick, of `dt` seconds, at `from` leaves
    /// a frost flask's burst of cold there.
    pub(in crate::combat) fn leave_cold(
        &mut self,
        grid: &impl TileGrid,
        from: Vec2,
        dt: f32,
        events: &mut Vec<Event>,
    ) {
        let begun = matches!(self.fighter.stance, Stance::Dodging { t, .. } if t <= dt + 1e-4);
        if begun && self.fighter.answers(Relic::Winterhem, HEM_EVERY) {
            frost::burst(&mut self.enemies, grid, from, events);
            let hem = Twist::Relic(Relic::Winterhem);
            self.fighter.tell(hem, Some(from), events);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{
        super::super::rules::{
            tests::{DT, HERE, NORTH, before, fight, foe, go, hall, nearly, struck},
            *,
        },
        *,
    };
    use crate::{
        items::{Character, Class, ItemIds, Place, Slot},
        loot,
        run::Run,
        save::format::Save,
        sigils::Sigil,
        training,
        world::World,
    };

    /// A fight in which the player has `relic` on, the rules of the perks
    /// `keys` and `weapon` in hand.
    fn wearing(relic: Relic, keys: &[&str], weapon: WeaponKind) -> Combat {
        let mut c = fight(&[], weapon);
        dress(&mut c.fighter, Some(relic), keys);
        c
    }

    fn dress(f: &mut Fighter, relic: Option<Relic>, keys: &[&str]) {
        let perks = keys.iter().flat_map(|key| training::rules_of(key));
        let own = relic.into_iter().flat_map(Relic::rules);
        f.take_rules(perks.chain(own.map(|rule| (Sigil::Relic, rule))));
    }

    /// Has a rule of nothing but `when` and `does` besides, to be seen
    /// answering or not.
    fn listen(c: &mut Combat, when: When, does: Does) {
        c.fighter.knack.rules.push(Trained {
            sigil: Sigil::Shatter,
            rule: Rule::On(on(when, does)),
            wait: 0.0,
        });
    }

    /// How often the relic was told of, and how often what listens was.
    fn told(events: &[Event]) -> (usize, usize) {
        let of = |whose| {
            let its = |e: &&Event| matches!(e, Event::Perk { sigil, .. } if *sigil == whose);
            events.iter().filter(its).count()
        };
        (of(Sigil::Relic), of(Sigil::Shatter))
    }

    fn dodge() -> Controls {
        Controls {
            dodge: true,
            ..Controls::default()
        }
    }

    /// `ch` puts on `relic`, whatever they had there before.
    fn put_on(ch: &mut Character, relic: Relic, slot: Slot) {
        let (mut rng, mut ids) = (Rng::new(7), ItemIds::starting_at(9000));
        let item = loot::relic(relic, ch.class, 1, &mut rng, &mut ids);
        let _ = ch.inventory.take(Place::Equipped(slot));
        assert!(ch.inventory.restore(Place::Equipped(slot), item));
    }

    fn world(class: Class, relic: Relic, slot: Slot) -> World {
        let mut world = World::with_class(Run::new(1), class);
        put_on(&mut world.character, relic, slot);
        world.apply_gear();
        world
    }

    #[test]
    fn the_raised_last_twice_as_long_for_the_crown() {
        let mut world = World::with_class(Run::new(1), Class::Necromancer);
        let life = |w: &World| w.combat.fighter.raises.unwrap().life;
        put_on(&mut world.character, Relic::UnburiedCrown, Slot::Head);
        // The same crown under its make's own name.
        let head = Place::Equipped(Slot::Head);
        let mut plain = world.character.inventory.take(head).unwrap();
        let crown = plain.clone();
        plain.name = "Crown".to_string();
        assert!(world.character.inventory.restore(head, plain));
        world.apply_gear();
        let (was, companions) = (life(&world), world.combat.fighter.companions);
        let _ = world.character.inventory.take(head);
        assert!(world.character.inventory.restore(head, crown));
        world.apply_gear();
        nearly(life(&world), 2.0 * was);
        nearly(world.combat.fighter.companions, 1.5 * companions);
        nearly(world.combat.fighter.healing, 0.5);
    }

    #[test]
    fn with_the_crown_all_healing_is_halved_and_once() {
        // Blood, by a trait and by an enchant, and what a rule gives.
        let healed = |healing: f32, by: fn(&mut Combat)| {
            let mut c = fight(&[], WeaponKind::Sword);
            c.enemies.push(foe(EnemyKind::Skeleton, before(0.9)));
            (c.fighter.healing, c.fighter.health) = (healing, 50.0);
            by(&mut c);
            c.fighter.health - 50.0
        };
        let sources: [fn(&mut Combat); 5] = [
            |c| {
                c.fighter.life_steal = 0.5;
                go(c, Controls::tap(true), 0.4);
            },
            |c| {
                c.fighter.gear.leech = 0.5;
                go(c, Controls::tap(true), 0.4);
            },
            |c| {
                listen(c, When::Dodged, Does::Heal(0.1));
                go(c, dodge(), DT);
            },
            |c| {
                dress(&mut c.fighter, None, &["empty-vessel"]);
                (c.fighter.iron, c.fighter.pent) = (DT, 20.0);
                go(c, Controls::default(), DT);
            },
            |c| _ = c.fighter.heal(8.0),
        ];
        for (i, by) in sources.into_iter().enumerate() {
            let whole = healed(1.0, by);
            assert!(whole > 1.0, "{i}: {whole}");
            nearly(healed(0.5, by), 0.5 * whole);
        }
        // A rest, and health's own return with Vigil on it. These go by
        // the character.
        let mut world = world(Class::Barbarian, Relic::UnburiedCrown, Slot::Head);
        world.combat.enemies.clear();
        world.combat.fighter.health = 10.0;
        let kind = crate::rest::Kind::Short;
        world.take_rest(kind);
        let f = &mut world.combat.fighter;
        let share = (f.health - 10.0) / f.max_health;
        nearly(share, 0.5 * kind.def().recovers);
        f.gear.vigil = 1.0;
        let (was, regen) = (f.health, f.health_regen);
        go(&mut world.combat, Controls::default(), 1.0);
        nearly(world.combat.fighter.health - was, 2.0 * regen);
    }

    /// An arrow in the air two tiles north of the player, coming at them.
    fn arrow(side: Side) -> Shot {
        let pos = before(2.0);
        Shot {
            kind: ShotKind::Arrow,
            side,
            passed: false,
            pos,
            prev_pos: pos,
            dir: -NORTH,
            speed: 20.0,
            damage: 12.0,
            knockback: 0.0,
            impact: 0.0,
            splash: 0.0,
            left: 4.0,
            pierce: 0,
            practised: false,
            skill: None,
            unbidden: false,
            homeward: false,
            by: None,
        }
    }

    #[test]
    fn mirrorwall_throws_back_a_shot_met_with_the_shield_and_no_other() {
        // How long the guard has been up, the stamina behind it, and
        // whether the arrow is thrown back.
        for side in [Side::Enemy, Side::Trap] {
            for (relic, guard, stamina, back) in [
                (Relic::Mirrorwall, Some(1.0), 100.0, true),
                (Relic::Mirrorwall, Some(0.0), 100.0, true),
                (Relic::Mirrorwall, None, 100.0, false),
                // The guard breaks.
                (Relic::Mirrorwall, Some(1.0), 5.0, false),
                (Relic::RedTithe, Some(1.0), 100.0, false),
            ] {
                // Out where it was loosed from, and right against them.
                for off in [4.0, 0.9] {
                    let mut c = wearing(relic, &[], WeaponKind::Sword);
                    c.enemies.push(foe(EnemyKind::Skeleton, before(off)));
                    listen(&mut c, When::Landed, Does::Edge(0.2));
                    listen(&mut c, When::Connected, Does::Edge(0.2));
                    c.fighter.sharpen(0.3);
                    c.fighter.stamina = stamina;
                    c.fighter.stance = guard.map_or(Stance::Open, |t| Stance::Guarding { t });
                    c.shots.push(Shot {
                        pos: HERE + NORTH * 0.5,
                        ..arrow(side)
                    });
                    let hold = Controls {
                        guard: guard.is_some(),
                        ..Controls::default()
                    };
                    let (mut pos, mut events) = (HERE, Vec::new());
                    for _ in 0..40 {
                        c.tick(&hall(), &mut pos, NORTH, hold, DT, &mut events);
                    }
                    let case = format!("{relic:?} {side:?} {guard:?} {stamina} {off}");
                    // The shield's doing: no Edge goes into it, and nothing
                    // answers it.
                    assert_eq!(told(&events), (usize::from(back), 0), "{case}");
                    let lost = 1000.0 - c.enemies[0].health;
                    nearly(lost, if back { 12.0 } else { 0.0 });
                    nearly(c.fighter.knack.edge, 0.3);
                    assert!(c.shots.is_empty(), "{case}");
                }
            }
        }
    }

    #[test]
    fn mirrorwall_makes_a_block_cost_half_as_much_again() {
        let cost = |relic: Option<Relic>, keys: &[&str], damage: f32| {
            let mut c = fight(&[], WeaponKind::Sword);
            dress(&mut c.fighter, relic, keys);
            c.fighter.still = STEADY_TIME;
            c.enemies.push(foe(EnemyKind::Skeleton, before(0.9)));
            struck(&mut c, 0, damage, Some(1.0));
            c.fighter.max_stamina - c.fighter.stamina
        };
        let wall = Some(Relic::Mirrorwall);
        for damage in [2.0, 20.0] {
            nearly(cost(wall, &[], damage), 1.5 * cost(None, &[], damage));
            nearly(
                cost(wall, &["rooted"], damage),
                0.5 * cost(wall, &[], damage),
            );
        }
        // Unbowed's most is still the most.
        let third = UNBOWED_COST * MAX_STAMINA;
        nearly(cost(None, &["unmoved"], 15.0), 15.0 * BLOCK_COST);
        nearly(cost(wall, &["unmoved"], 15.0), third);
    }

    #[test]
    fn a_shot_costs_mirrorwall_no_more_than_a_third_of_all_the_stamina() {
        let cost = |relic: Relic, side: Side, damage: f32| {
            let mut c = wearing(relic, &[], WeaponKind::Sword);
            c.fighter.stance = Stance::Guarding { t: 1.0 };
            let shot = Shot {
                damage,
                ..arrow(side)
            };
            let how = c.fighter.receive_shot(&shot, NORTH, &mut Vec::new());
            (how, MAX_STAMINA - c.fighter.stamina)
        };
        for side in [Side::Enemy, Side::Trap] {
            let (how, light) = cost(Relic::Mirrorwall, side, 10.0);
            assert_eq!(how, Outcome::Blocked);
            nearly(light, 15.0 * BLOCK_COST);
            // One that breaks any other guard.
            let (how, heavy) = cost(Relic::Mirrorwall, side, 90.0);
            assert_eq!(how, Outcome::Blocked);
            nearly(heavy, MIRROR_MOST * MAX_STAMINA);
            assert_eq!(cost(Relic::RedTithe, side, 90.0).0, Outcome::Hit);
        }
    }

    #[test]
    fn a_dodge_in_hollow_hands_parries_the_first_blow_to_meet_it_in_time() {
        for weapon in [WeaponKind::Sword, WeaponKind::Bow, WeaponKind::Staff] {
            let mut c = wearing(Relic::HollowHands, &[], weapon);
            c.fighter.gear.riposte = 0.5;
            listen(&mut c, When::Parried, Does::Stamina(1.0));
            listen(&mut c, When::Slipped, Does::Edge(0.1));
            c.enemies.push(foe(EnemyKind::Skeleton, before(0.9)));
            // Twice over: the next dodge parries again.
            for _ in 0..2 {
                (c.enemies[0].poise, c.fighter.riposte) = (1.0, 0.0);
                c.enemies[0].mind = Mind::Recovering { t: 0.0 };
                c.fighter.knack.edge = 0.0;
                c.fighter.stamina = 90.0;
                go(&mut c, dodge(), DT);
                let meet = |c: &mut Combat| {
                    let stance = c.fighter.stance;
                    let mut events = Vec::new();
                    let e = &mut c.enemies[0];
                    let offset = HERE - e.pos;
                    let f = &mut c.fighter;
                    let how = land_on_player(&hall(), e, f, 9.0, offset, NORTH, &mut events);
                    assert_eq!(c.fighter.stance, stance, "the dodge goes on");
                    (how, told(&events), events)
                };
                // The first is a parry, with all that a parry is.
                let (how, told, events) = meet(&mut c);
                assert_eq!((how, told), (Outcome::Parried, (1, 1)), "{weapon:?}");
                assert!(events.contains(&Event::Parried) && !events.contains(&Event::Evaded));
                assert!(c.enemies[0].is_staggered());
                assert!(c.fighter.riposte > 0.0);
                nearly(c.fighter.knack.edge, 0.0);
                // The second is only dodged, and told of as a dodge is.
                let (how, told, events) = meet(&mut c);
                assert_eq!((how, told), (Outcome::Dodged, (0, 1)));
                assert!(events.contains(&Event::Evaded));
                nearly(c.fighter.knack.edge, 0.1);
                assert_eq!(c.fighter.health, 200.0);
                go(
                    &mut c,
                    Controls::default(),
                    DODGE_TIME + DODGE_COOLDOWN - DT,
                );
            }
        }
        // One that comes later than a guard would have parried it.
        let mut c = wearing(Relic::HollowHands, &[], WeaponKind::Sword);
        go(&mut c, dodge(), PARRY_WINDOW + DT);
        let how = c.fighter.receive(9.0, NORTH, NORTH, &mut Vec::new());
        assert_eq!(how, Outcome::Dodged);
        // And anyone else's dodge is a dodge.
        let mut c = wearing(Relic::Winterhem, &[], WeaponKind::Sword);
        go(&mut c, dodge(), DT);
        let how = c.fighter.receive(9.0, NORTH, NORTH, &mut Vec::new());
        assert_eq!(how, Outcome::Dodged);
    }

    #[test]
    fn a_shot_the_hollow_hands_parry_turns_back_where_a_parry_s_would() {
        for (keys, lost) in [(&["returning-tide"][..], 12.0), (&[], 0.0)] {
            let mut c = wearing(Relic::HollowHands, keys, WeaponKind::Sword);
            c.enemies.push(foe(EnemyKind::Skeleton, before(4.0)));
            c.shots.push(arrow(Side::Enemy));
            let events = go(&mut c, dodge(), 0.5);
            assert!(events.contains(&Event::Parried), "{keys:?}");
            nearly(1000.0 - c.enemies[0].health, lost);
            assert!(c.shots.is_empty(), "it is spent on them otherwise");
        }
    }

    #[test]
    fn hollow_hands_raise_no_guard_and_en_garde_parries_as_ever() {
        let hold = Controls {
            guard: true,
            ..Controls::default()
        };
        let mut c = wearing(Relic::HollowHands, &[], WeaponKind::Sword);
        go(&mut c, hold, DT);
        assert_eq!(c.fighter.stance, Stance::Open);
        // One that was up as they were put on comes down.
        c.fighter.stance = Stance::Guarding { t: 0.0 };
        go(&mut c, hold, DT);
        assert_eq!(c.fighter.stance, Stance::Open);
        go(
            &mut wearing(Relic::Winterhem, &[], WeaponKind::Sword),
            hold,
            DT,
        );

        c.fighter.learn([None, Some(Skill::EnGarde)]);
        c.fighter.blade = true;
        c.enemies.push(foe(EnemyKind::Skeleton, before(0.9)));
        let press = Controls {
            skill: Some(1),
            ..Controls::default()
        };
        go(&mut c, press, 0.3);
        assert!(c.fighter.is_on_guard());
        let e = &mut c.enemies[0];
        let (offset, mut events) = (HERE - e.pos, Vec::new());
        let how = land_on_player(&hall(), e, &mut c.fighter, 9.0, offset, NORTH, &mut events);
        assert_eq!((how, told(&events).0), (Outcome::Parried, 0));
        assert!(events.iter().any(|e| matches!(e, Event::Countered { .. })));

        // And the player is told why there is no guard.
        let mut world = world(Class::Barbarian, Relic::HollowHands, Slot::Hands);
        world.phase = crate::world::Phase::Playing;
        let mut input = engine::InputState::default();
        input.key(crate::world::GUARD_KEYS[0], true);
        world.tick(&input, DT);
        assert_eq!(world.notice(), Some(crate::sheet::NO_GUARD));
        assert_eq!(world.combat.fighter.stance, Stance::Open);
    }

    #[test]
    fn gravewalkers_are_heard_from_half_as_far_and_never_run() {
        let mut runs = [0.0; 2];
        let mut noticed = [0.0; 2];
        for (i, worn) in [false, true].into_iter().enumerate() {
            let mut world = World::with_class(Run::new(1), Class::Barbarian);
            let _ = world.character.inventory.take(Place::Equipped(Slot::Feet));
            if worn {
                put_on(&mut world.character, Relic::Gravewalkers, Slot::Feet);
                // Only the rule: what else the boots carry is not theirs.
                let boots = Place::Equipped(Slot::Feet);
                let mut item = world.character.inventory.take(boots).unwrap();
                item.modifiers.clear();
                item.bonuses = Default::default();
                assert!(world.character.inventory.restore(boots, item));
            }
            world.apply_gear();
            world.combat.enemies.clear();
            world.phase = crate::world::Phase::Playing;
            world.combat.fighter.stamina = world.combat.fighter.max_stamina;
            noticed[i] = world.combat.fighter.noticed_by(EnemyKind::Skeleton);
            assert_eq!(world.combat.fighter.can_sprint(), !worn);
            let mut input = engine::InputState::default();
            input.key(engine::KeyCode::KeyW, true);
            input.key(engine::KeyCode::ShiftLeft, true);
            world.tick(&input, DT);
            let f = &world.combat.fighter;
            assert_eq!((f.sprinting, f.stamina < f.max_stamina), (!worn, !worn));
            runs[i] = world.player.pos.distance(world.player.prev_pos);
        }
        nearly(noticed[1], 0.5 * noticed[0]);
        assert!(runs[1] > 0.0 && runs[1] < 0.8 * runs[0], "{runs:?}");
    }

    #[test]
    fn winterhem_leaves_cold_where_a_dodge_began_and_not_again_for_a_while() {
        let mut c = wearing(Relic::Winterhem, &[], WeaponKind::Bow);
        // Beside where it begins, just out of its reach, and by its end.
        for at in [
            HERE + Vec2::X,
            HERE + Vec2::X * (frost::REACH + 0.1),
            HERE - NORTH * (DODGE_DISTANCE + 1.0),
        ] {
            c.enemies.push(foe(EnemyKind::Skeleton, at));
        }
        c.enemies[0].mind = Mind::Idle;
        c.enemies[0].lost = 100.0;
        for kind in [When::Landed, When::Broke, When::Connected] {
            listen(&mut c, kind, Does::Edge(0.1));
        }
        let chills = |c: &mut Combat| {
            for e in &mut c.enemies {
                e.chilled = 0.0;
            }
            c.fighter.stamina = MAX_STAMINA;
            let events = go(c, dodge(), DT);
            let burst = |e: &&Event| matches!(e, Event::FrostBurst { pos } if *pos == HERE);
            let bursts = events.iter().filter(burst).count();
            assert_eq!(told(&events), (bursts, 0));
            nearly(c.fighter.stamina, MAX_STAMINA - 1.2 * DODGE_COST);
            c.enemies
                .iter()
                .map(|e| e.chilled > 0.0)
                .collect::<Vec<_>>()
        };
        assert_eq!(chills(&mut c), [true, false, false]);
        assert!(c.enemies[0].chilled > frost::CHILL_TIME - 0.1);
        assert!(c.enemies.iter().all(|e| e.health == 1000.0));
        go(&mut c, Controls::default(), HEM_EVERY / 2.0);
        assert_eq!(chills(&mut c), [false; 3]);
        go(&mut c, Controls::default(), HEM_EVERY / 2.0);
        assert_eq!(chills(&mut c), [true, false, false]);
        // What is enough for anyone else's dodge is not for this one.
        go(&mut c, Controls::default(), 1.0);
        c.fighter.stamina = DODGE_COST + 1.0;
        let events = go(&mut c, dodge(), DT);
        assert!(events.contains(&Event::OutOfStamina));
        assert_eq!(c.fighter.stance, Stance::Open);
    }

    fn nova() -> Controls {
        Controls {
            skill: Some(0),
            ..Controls::default()
        }
    }

    /// A Mage in Red Tithe with a Nova, whose mana is `mana` and does not
    /// come back.
    fn tithing(keys: &[&str], weapon: WeaponKind, mana: f32) -> Combat {
        let mut c = wearing(Relic::RedTithe, keys, weapon);
        c.fighter.learn([Some(Skill::Nova), None]);
        (c.fighter.mana, c.fighter.mana_regen) = (mana, 0.0);
        listen(&mut c, When::Low, Does::Edge(0.1));
        c
    }

    #[test]
    fn red_tithe_takes_the_mana_a_skill_is_short_of_in_health() {
        use crate::hud::{SkillLook, skill_look};
        let Cost::Mana(cost) = Skill::Nova.def().cost else {
            unreachable!()
        };
        // The mana and health there are, and what they come to: a point of
        // mana is a two hundredth of 200 health.
        let price = cost;
        for (mana, health, left) in [
            (cost + 5.0, 100.0, Some((5.0, 100.0))),
            (cost - 5.0, 100.0, Some((0.0, 95.0))),
            (0.0, 100.0, Some((0.0, 100.0 - price))),
            (0.0, price + 1.0, Some((0.0, 1.0))),
            // Never the last point.
            (0.0, price + 0.5, None),
        ] {
            let mut c = tithing(&[], WeaponKind::Staff, mana);
            c.fighter.health = health;
            // The well by the key says what the key will do.
            let ready = skill_look(&c.fighter, 0) == SkillLook::Ready;
            assert_eq!(ready, left.is_some(), "{mana} {health}");
            let events = go(&mut c, nova(), DT);
            let why = Refusal::Mana;
            let skill = Skill::Nova;
            let refused = events.contains(&Event::SkillRefused { skill, why });
            assert_eq!(refused, left.is_none());
            assert_eq!(events.contains(&Event::OutOfMana), refused);
            let (mana, health) = left.unwrap_or((mana, health));
            nearly(c.fighter.mana, mana);
            nearly(c.fighter.health, health);
            // What it costs is no blow, and nothing answers it.
            let tithed = usize::from(left.is_some_and(|l| l.0 == 0.0));
            assert_eq!(told(&events), (tithed, 0));
        }
    }

    #[test]
    fn red_tithe_pays_for_a_bolt_and_never_beside_overchannel() {
        for weapon in [WeaponKind::Staff, WeaponKind::Wand] {
            for (keys, by_tithe) in [(&[][..], 1), (&["overchannel"], 0)] {
                let mut c = tithing(keys, weapon, 0.0);
                let cost = c.fighter.weapon.mana_cost;
                let events = go(&mut c, Controls::tap(true), 0.1);
                assert_eq!(told(&events).0, by_tithe);
                assert!(events.contains(&Event::SwingStarted));
                nearly(c.fighter.health, 200.0 - cost);
            }
            let mut c = tithing(&[], weapon, 0.0);
            c.fighter.health = 1.0;
            let events = go(&mut c, Controls::tap(true), 0.1);
            assert!(events.contains(&Event::OutOfMana));
            assert_eq!((c.fighter.health, told(&events)), (1.0, (0, 0)));
        }
        // What is free already costs no blood: Blood Price's skills, on low
        // health.
        let mut c = tithing(&["blood-price"], WeaponKind::Staff, 0.0);
        c.fighter.health = 80.0;
        go(&mut c, nova(), DT);
        assert_eq!(c.fighter.health, 80.0);
    }

    #[test]
    fn second_grave_answers_once_and_after_all_that_is_the_player_s_own() {
        let mut c = wearing(Relic::SecondGrave, &["last-stand"], WeaponKind::Sword);
        let f = &mut c.fighter;
        let blow = |f: &mut Fighter| {
            f.knack.ward = 0.0;
            let mut events = Vec::new();
            f.receive(1.0e4, NORTH, NORTH, &mut events);
            let heard = events.contains(&Event::GraveRefused);
            assert_eq!(heard, told(&events).0 == 1, "{events:?}");
            (f.health, told(&events).0)
        };
        assert_eq!(blow(f), (1.0, 0), "Last Stand's");
        assert!(!f.grave_spent);
        assert_eq!(blow(f), (40.0, 1));
        assert!(f.grave_spent && f.slain_by.is_none());
        // Off and on again it is as spent as it was.
        dress(f, None, &[]);
        dress(f, Some(Relic::SecondGrave), &[]);
        assert_eq!(blow(f).1, 0);
        assert!(f.is_dead());
        // Nor does getting up from that make it whole.
        f.rise();
        assert!(f.grave_spent);
        // Fire is a death as any other.
        f.grave_spent = false;
        let by = Slayer::Enemy {
            name: "Drake",
            elite: false,
        };
        f.burn(1.0e4, by, &mut Vec::new());
        assert_eq!((f.health, f.slain_by), (40.0, None));
    }

    #[test]
    fn second_grave_stays_spent_on_its_floor_and_is_whole_on_the_next() {
        let mut world = world(Class::Monk, Relic::SecondGrave, Slot::RingLeft);
        world.leave_town();
        world.combat.enemies.clear();
        let spent = |w: &World| w.combat.fighter.grave_spent;
        let resumed = |w: &World| {
            let text = w.to_save(7).unwrap().to_text();
            (World::from_save(&Save::parse(&text).unwrap()), text)
        };
        let (again, text) = resumed(&world);
        assert!(!spent(&again) && !text.contains("grave = "), "{text}");
        let f = &mut world.combat.fighter;
        f.receive(1.0e4, NORTH, NORTH, &mut Vec::new());
        assert!(!f.is_dead() && f.grave_spent);
        let (mut again, text) = resumed(&world);
        assert!(spent(&again) && text.contains("\ngrave = spent\n"));
        // To town and back, played on and carried on from a save there.
        again.visit_town();
        assert!(again.town.is_some());
        let (mut third, _) = resumed(&again);
        for w in [&mut again, &mut third] {
            w.leave_town();
            assert!(w.town.is_none() && spent(w));
        }
        // Down the stairs it is whole.
        again.set_floor(Run::at_depth(1, 2).generate_floor());
        assert!(!spent(&again));
    }
}
