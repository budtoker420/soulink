//! The smoke bomb a Rogue throws at their own feet (spec 4.5): for a few
//! seconds nothing near by knows where they have gone.
//!
//! What is lost in it ([`Enemy::lost`]) drops whatever it was doing and
//! stands as one that never noticed the player, neither seeing nor hearing
//! them, until the smoke thins or something strikes it. Then it finds them
//! again as any idle thing would. A blow out of the smoke is a blow at one
//! unaware. A sub-boss or a boss is not fooled.

use engine::glam::Vec2;

use crate::combat::{Enemy, Event};

/// How far from where it bursts the smoke reaches, in tiles.
pub const REACH: f32 = 5.0;
/// Seconds what is caught in it has lost the player for.
pub const LOST_TIME: f32 = 4.0;

/// Bursts one at `pos` among `enemies`. Returns how many lost the player
/// who had them in mind a moment ago.
pub fn burst(enemies: &mut [Enemy], pos: Vec2, events: &mut Vec<Event>) -> usize {
    let mut fooled = 0;
    for e in enemies {
        if !e.is_alive() || e.kind.is_boss_tier() || e.pos.distance(pos) > REACH {
            continue;
        }
        fooled += usize::from(e.is_after_the_player());
        e.lose(LOST_TIME);
    }
    events.push(Event::SmokeBurst { pos });
    fooled
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::combat::{Combat, Controls, EnemyKind, Mind};
    use crate::grid::AsciiGrid;
    use crate::items::{Attributes, Item, ItemId, Rarity};

    const DT: f32 = 1.0 / 60.0;

    fn run(combat: &mut Combat, at: Vec2, seconds: f32) -> Vec<Event> {
        let mut rows = vec!["############"];
        rows.extend(["#..........#"; 10]);
        rows.push("############");
        let grid = AsciiGrid::new(&rows);
        let mut events = Vec::new();
        for _ in 0..(seconds / DT).round() as u32 {
            let mut pos = at;
            let still = Controls::default();
            combat.tick(&grid, &mut pos, Vec2::NEG_Y, still, DT, &mut events);
        }
        events
    }

    fn chasing(kind: EnemyKind, pos: Vec2) -> Enemy {
        let mut e = Enemy::new(kind, false, 1, pos);
        e.mind = Mind::Chasing;
        e
    }

    #[test]
    fn what_is_in_the_smoke_loses_the_player_and_finds_them_again() {
        let at = Vec2::new(5.5, 5.5);
        let mut combat = Combat::new();
        combat.fighter.health = 1e6;
        combat.fighter.max_health = 1e6;
        combat.enemies = vec![chasing(EnemyKind::Skeleton, at + Vec2::new(0.0, -2.0))];
        let mut events = Vec::new();
        assert_eq!(burst(&mut combat.enemies, at, &mut events), 1);
        assert_eq!(events, [Event::SmokeBurst { pos: at }]);
        // It stands there, a step from them, and does nothing.
        let from = combat.enemies[0].pos;
        let quiet = run(&mut combat, at, LOST_TIME - 0.1);
        assert!(quiet.is_empty(), "{quiet:?}");
        assert_eq!(combat.enemies[0].mind, Mind::Idle);
        assert_eq!(combat.enemies[0].pos, from);
        // Then the smoke thins.
        let found = run(&mut combat, at, 0.3);
        assert!(matches!(found[0], Event::EnemyNoticed { .. }), "{found:?}");
    }

    #[test]
    fn a_blow_out_of_the_smoke_ends_it_for_the_one_struck() {
        let at = Vec2::new(5.5, 5.5);
        let mut combat = Combat::new();
        combat.fighter.weapon.damage = 1.0;
        combat.enemies = vec![
            chasing(EnemyKind::Brute, at - Vec2::Y),
            chasing(EnemyKind::Skeleton, at + Vec2::Y * 2.0),
        ];
        burst(&mut combat.enemies, at, &mut Vec::new());
        let rows = ["############"; 1]
            .into_iter()
            .chain(["#..........#"; 10])
            .chain(["############"]);
        let grid = AsciiGrid::new(&rows.collect::<Vec<_>>());
        let mut events = Vec::new();
        for i in 0..30 {
            let mut pos = at;
            let swing = Controls::tap(i == 0);
            combat.tick(&grid, &mut pos, Vec2::NEG_Y, swing, DT, &mut events);
        }
        assert!(events.iter().any(|e| matches!(e, Event::Struck { .. })));
        assert!(combat.enemies[0].is_after_the_player());
        // The other has not heard a thing.
        assert_eq!(combat.enemies[1].mind, Mind::Idle);
    }

    #[test]
    fn only_a_rogue_can_use_what_is_made_for_one() {
        use crate::{
            items::{Class, Consumable, ItemKind, Place},
            potions::Drink,
            run::Run,
            world::World,
        };
        for class in [Class::Mage, Class::Rogue] {
            for what in [Consumable::SmokeBomb, Consumable::VenomVial] {
                let mut world = World::with_class(Run::new(1), class);
                let at = Place::Belt(0);
                let _ = world.character.inventory.take(at);
                let item = Item {
                    id: ItemId(900),
                    name: what.def().name.to_string(),
                    rarity: Rarity::Common,
                    kind: ItemKind::Consumable(what),
                    bonuses: Attributes::ZERO,
                    item_level: 1,
                    enchants: Vec::new(),
                    modifiers: Vec::new(),
                };
                assert!(world.character.inventory.restore(at, item));
                let used = matches!(world.drink_belt(0), Drink::Drank(_));
                assert_eq!(used, class == Class::Rogue, "{class:?} {what:?}");
                // What is refused stays on the belt, what is used is gone.
                assert_eq!(world.character.inventory.get(at).is_none(), used);
                let coated = world.combat.fighter.coated > 0;
                assert_eq!(coated, used && what == Consumable::VenomVial);
                // The burst is told to the ears and the eyes next tick.
                world.tick(&engine::InputState::default(), DT);
                let heard = |e: &Event| matches!(e, Event::SmokeBurst { .. });
                let bomb = used && what == Consumable::SmokeBomb;
                assert_eq!(world.events.iter().any(heard), bomb);
            }
        }
    }

    #[test]
    fn it_does_not_fool_a_boss_nor_reach_across_the_floor() {
        let at = Vec2::new(5.5, 5.5);
        let mut enemies = vec![
            chasing(EnemyKind::Lord, at + Vec2::X),
            chasing(EnemyKind::Skeleton, at + Vec2::X * (REACH + 1.0)),
        ];
        assert_eq!(burst(&mut enemies, at, &mut Vec::new()), 0);
        assert!(enemies.iter().all(|e| e.mind == Mind::Chasing));
    }
}
