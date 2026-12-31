//! Magic that shows: a worn enchant at its work, and whatever else is done
//! by magic and has no light or motes of its own already.
//!
//! The rule (docs/ART.md 2.4) is a few small motes, in the magic's own
//! colour, where the thing is done, and nothing a player would have to look
//! past. What happens at every blow shows a mote or two; what happens once
//! in a while shows three to five. Each enchant is seen once a tick,
//! however many did its work, as it is heard.

use engine::glam::{Vec2, Vec3};

use super::{BEFORE, LOW, Me, chest_height, over, wall_ahead};
use crate::{
    actors::linear,
    combat::{Combat, EnemyKind, Event, Feat, Mind, RISE_TIME},
    enchants::Enchant,
    grid::TileGrid,
    hud,
    particles::{Effect, FAR, Particles, colour},
    sound::ENCHANT_AFTER_KILL,
    world::World,
};

/// The strength of what shows at every blow: a mote or two.
const TOUCH: f32 = 0.4;
/// And of each of the things a kill or a block gives back: three.
const GIFT: f32 = 0.75;
/// Seconds between what one kill gives back and the next, and how far aside
/// of one another they come in: three small things, not one big one.
const GIFT_APART: f32 = 0.1;
const GIFT_ASIDE: f32 = 0.1;
/// How far off what is drawn in to the player starts, at least and at most,
/// however far off it was won: near enough to be seen coming.
const DRAWN_FROM: (f32, f32) = (0.7, 1.2);
/// Where it makes for: how far ahead of the player, and how high. Low in
/// the view, but not so low that it goes behind the belt.
const DRAWN_TO: f32 = 0.5;
const DRAWN_LOW: f32 = 0.48;
/// Nothing is drawn in from higher than this: under the middle of the view.
const DRAWN_HIGH: f32 = 0.6;

/// Motes a second off an enchanted thing on the floor, in the light of one
/// of its enchants: on the finest, beside those in its rarity's colour.
const ENCHANTED: f32 = 0.4;
/// Motes a second round a player whom Vigil is mending.
const VIGIL: f32 = 0.5;
/// How far to either side of the middle of the view they rise.
const VIGIL_ASIDE: f32 = 0.35;
/// Motes a second off a secret door the sight elixir has shown, while the
/// elixir lasts.
const GLIMMER: f32 = 2.5;
/// Motes a second round an enemy gathering a spell, and up out of the floor
/// round one calling up the dead.
const GATHERING: f32 = 12.0;
/// Embers a second drawn in to an enemy about to blink, which is gone in a
/// quarter of one: eight or so. How far out from its body they set off, and
/// their colour, which is a cinder's.
const BLINKING: f32 = 34.0;
const BLINKING_FROM: f32 = 0.2;
const BLINKING_LIGHT: u32 = 0xe8862a;

/// Motes a second off the head of an enemy a Death Mark is on.
const MARKED: f32 = 1.5;

/// Motes a second off an enemy quickened by a mourner's keening, their
/// colour, and the strength of what goes to each from her as she lets it
/// go: six or so.
const KEENED: f32 = 1.5;
const KEENED_LIGHT: u32 = 0xb4a2c6;
const KEENED_GIFT: f32 = 1.5;

/// Motes a second round a boss that has let the player go and is mending at
/// home: some two dozen for all of its health. And how many more as it is
/// whole again.
const MENDING: f32 = 14.0;
pub(super) const RESTORED: u32 = 8;

/// The sight elixir's own colour, in the glass and out of it.
pub(super) const SIGHT: u32 = 0x7aa050;

/// How a worn enchant shows itself when it does its work.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) enum Tell {
    /// Motes off the enemy it was done to, along the blow, of this strength.
    Off(f32),
    /// Motes drawn in to the player from whoever it was won from: of this
    /// strength, this many seconds after, and this far to the right.
    Drawn {
        strength: f32,
        wait: f32,
        aside: f32,
    },
    /// Motes streaming by the player, low, as they dash: of this strength.
    Past(f32),
}

/// How `enchant` shows, if an [`Event::Proc`] of it is to be seen. Riposte
/// and Ambush come off the enemy as the one great blow they are, Flurry's
/// full count, Thorns' bite, a Contagion caught and a Feint as less; what a
/// kill gives back comes in to the player as it is heard, stamina, then
/// mana, then coin, and what a block does at once; and what works at every
/// blow is a mote or two.
///
/// Every enchant is named here, so a new one must say how it shows before
/// the game builds.
pub(super) const fn tell(enchant: Enchant) -> Option<Tell> {
    Some(match enchant {
        Enchant::Riposte | Enchant::Ambush => Tell::Off(1.25),
        Enchant::Flurry => Tell::Off(1.0),
        Enchant::Thorns | Enchant::Contagion | Enchant::Feint | Enchant::Rimed => Tell::Off(0.75),
        Enchant::Cruel
        | Enchant::GiantSlayer
        | Enchant::Steady
        | Enchant::Berserk
        | Enchant::Brittle
        | Enchant::Defiant
        | Enchant::Pack => Tell::Off(TOUCH),
        Enchant::Leeching => Tell::Drawn {
            strength: TOUCH,
            wait: 0.0,
            aside: 0.0,
        },
        Enchant::Reaver => Tell::Drawn {
            strength: GIFT,
            wait: ENCHANT_AFTER_KILL,
            aside: 0.0,
        },
        Enchant::Siphoning => Tell::Drawn {
            strength: GIFT,
            wait: ENCHANT_AFTER_KILL + GIFT_APART,
            aside: GIFT_ASIDE,
        },
        Enchant::Plunder => Tell::Drawn {
            strength: GIFT,
            wait: ENCHANT_AFTER_KILL + 2.0 * GIFT_APART,
            aside: -GIFT_ASIDE,
        },
        Enchant::Slipstream => Tell::Past(1.0),
        Enchant::Resolve | Enchant::Practised | Enchant::Bracing => Tell::Drawn {
            strength: GIFT,
            wait: 0.0,
            aside: 0.0,
        },
        // Seen by other ways: as the wound itself is, and while it mends
        // ([`World::stir_magic`]).
        Enchant::Rending | Enchant::Vigil => return None,
    })
}

/// Whom the enchant told of at `events[i]` did its work on: the last struck
/// or slain before it; for Thorns, told of before they bite, the next; for
/// Contagion, told of before it is caught, whoever catches it; and for what
/// answers a blow taken, dodged or blocked, whoever dealt it. None for what a
/// skill used or a potion drunk gives, for a shot only
/// now loosed, a blocked one, or a hook, which nothing in its tick tells of.
fn done_to(events: &[Event], i: usize) -> Option<(EnemyKind, Vec2)> {
    let struck = |e: &Event| match *e {
        Event::Struck { kind, pos } | Event::EnemyDied { kind, pos, .. } => Some(Some((kind, pos))),
        Event::ShotFired { .. } => Some(None),
        _ => None,
    };
    let (before, after) = events.split_at(i);
    let enchant = match events[i] {
        Event::Proc { enchant } => Some(enchant),
        _ => None,
    };
    match enchant {
        Some(Enchant::Thorns) => after.iter().find_map(struck).flatten(),
        Some(Enchant::Contagion) => after.iter().find_map(|e| match *e {
            Event::Poisoned { kind, pos, .. } | Event::Marked { kind, pos } => Some((kind, pos)),
            _ => None,
        }),
        Some(Enchant::Feint | Enchant::Resolve | Enchant::Rimed) => {
            before.iter().rev().find_map(|e| match *e {
                Event::EnemyBlow {
                    kind,
                    pos,
                    reached: true,
                }
                | Event::EnemyFeatDone {
                    feat: Feat::Slam,
                    kind,
                    pos,
                } => Some((kind, pos)),
                _ => None,
            })
        }
        // The player's own doing, whoever else was struck this tick.
        Some(Enchant::Practised | Enchant::Bracing) => None,
        _ => before.iter().rev().find_map(struck).flatten(),
    }
}

impl Particles {
    /// Shows each worn enchant that did its work in this tick's `events`:
    /// once, on whoever of those it was done to is most nearly ahead.
    pub(super) fn see_enchants(
        &mut self,
        events: &[Event],
        grid: &impl TileGrid,
        combat: &Combat,
        me: &Me,
    ) {
        let ahead =
            |&(_, pos): &(EnemyKind, Vec2)| (pos - me.pos).normalize_or_zero().dot(me.forward);
        for (i, event) in events.iter().enumerate() {
            let enchant = match *event {
                Event::Proc { enchant } => enchant,
                _ => continue,
            };
            if events[..i].contains(event) {
                continue;
            }
            let whom = (i..events.len())
                .filter(|&j| events[j] == *event)
                .filter_map(|j| done_to(events, j))
                .max_by(|a, b| ahead(a).total_cmp(&ahead(b)));
            self.show(enchant, whom, grid, combat, me);
        }
    }

    /// Shows `enchant` having done its work on `whom`, or on nobody yet.
    fn show(
        &mut self,
        enchant: Enchant,
        whom: Option<(EnemyKind, Vec2)>,
        grid: &impl TileGrid,
        combat: &Combat,
        me: &Me,
    ) {
        let tint = colour(enchant.light());
        let before = over(me.pos + me.forward * BEFORE, LOW);
        match (tell(enchant), whom) {
            (None, _) => {}
            // From the side the player sees, and on the way the blow went.
            (Some(Tell::Off(strength)), Some((kind, pos))) => {
                let dir = (pos - me.pos).try_normalize().unwrap_or(me.forward);
                let at = over(pos - dir * kind.base().radius * 0.7, chest_height(kind));
                self.burst_in(Effect::Charm, at, over(dir, 0.6), strength, tint);
            }
            // Off the bow, or whatever it was loosed from.
            (Some(Tell::Off(strength)), None) => {
                self.burst_in(Effect::Charm, before, over(me.forward, 0.2), strength, tint);
            }
            (
                Some(Tell::Drawn {
                    strength,
                    wait,
                    aside,
                }),
                whom,
            ) => {
                let from = whom.map(|(kind, pos)| (pos, chest_height(kind)));
                self.draw_in(from, strength, wait, aside, tint, grid, me);
            }
            (Some(Tell::Past(strength)), _) => {
                let dash = combat.fighter.dashed.normalize_or_zero();
                self.burst_in(Effect::Drawn, before, over(-dash, 0.15), strength, tint);
            }
        }
    }

    /// Motes drawn in to the player, low, from the way `from` lies (a place
    /// on the ground and a height), or from ahead if that is out of view.
    #[allow(clippy::too_many_arguments)]
    fn draw_in(
        &mut self,
        from: Option<(Vec2, f32)>,
        strength: f32,
        wait: f32,
        aside: f32,
        tint: Vec3,
        grid: &impl TileGrid,
        me: &Me,
    ) {
        let (pos, high) = from.unwrap_or((me.pos, DRAWN_HIGH));
        let to = pos - me.pos;
        let way = to
            .try_normalize()
            .filter(|way| way.dot(me.forward) > 0.7)
            .unwrap_or(me.forward);
        let far = to.length().clamp(DRAWN_FROM.0, DRAWN_FROM.1);
        // Never out of the wall behind whoever it was.
        let far = wall_ahead(grid, me.pos, way, far).unwrap_or(far);
        let right = me.forward.perp() * aside;
        let start = over(me.pos + way * far + right, high.min(DRAWN_HIGH));
        let end = over(me.pos + me.forward * DRAWN_TO + right, DRAWN_LOW);
        self.burst_after(wait, Effect::Drawn, start, end - start, strength, tint);
    }

    /// One mote of a boss of `kind` mending at `pos`, risen from somewhere
    /// about its body, in the green light Vigil mends the player in.
    pub(super) fn mends(&mut self, kind: EnemyKind, pos: Vec2) {
        let turn = self.between(0.0, std::f32::consts::TAU);
        let at = pos + Vec2::from_angle(turn) * (kind.base().radius + 0.1);
        let high = self.between(0.15, 1.2 * chest_height(kind));
        let one = 1.0 / Effect::Draught.def().count;
        let tint = colour(Enchant::Vigil.light());
        self.burst_in(Effect::Draught, over(at, high), Vec3::Y, one, tint);
    }

    /// A mourner of `kind` at `pos` letting her keening go: motes out of her
    /// mouth to everyone whom it has just quickened.
    pub(super) fn keened(&mut self, kind: EnemyKind, pos: Vec2, combat: &Combat) {
        let Some(keen) = kind.keen() else { return };
        let mouth = over(pos, 1.5 * chest_height(kind));
        for e in &combat.enemies {
            // Only this tick's: the rest had it from another.
            if e.pos != pos && e.quickened > keen.lasts - 0.05 {
                let way = over(e.pos, chest_height(e.kind)) - mouth;
                let tint = colour(KEENED_LIGHT);
                self.burst_in(Effect::Drawn, mouth, 1.5 * way, KEENED_GIFT, tint);
            }
        }
    }

    /// The dead a caster of spells has called up at `pos`, coming up out of
    /// the floor. What others call comes of its own accord, in no light.
    pub(super) fn called_up(&mut self, kind: EnemyKind, feat: Feat, combat: &Combat) {
        if feat != Feat::Summons || kind.spell().is_none() {
            return;
        }
        for e in combat.enemies.iter().filter(|e| e.rising >= RISE_TIME) {
            self.burst(Effect::Raise, over(e.pos, 0.05), Vec3::Y, 0.4);
            self.burst(Effect::Dust, over(e.pos, 0.05), Vec3::Y, 0.8);
        }
    }
}

impl World {
    /// What magic goes on by itself near the player: enchanted things on the
    /// floor, Vigil mending them, the doors a sight elixir has shown, an
    /// enemy working up to a spell, a call or a blink, a Death Mark, a
    /// mourner's keening on whoever heard it, and a boss mending at home.
    pub(super) fn stir_magic(&mut self, near: impl Fn(Vec2) -> bool, dt: f32) {
        let (me, forward) = (self.player.pos, self.player.forward());
        let sighted = self.effects.sight_active();
        let out = &mut self.particles;
        for lying in self.ground.items() {
            let enchants = &lying.item.enchants;
            if enchants.is_empty() || !near(lying.pos) || !out.due(ENCHANTED, dt) {
                continue;
            }
            // Each in its turn, as the dice have it.
            let which = out.between(0.0, enchants.len() as f32) as usize;
            let tint = colour(enchants[which.min(enchants.len() - 1)].kind.light());
            out.burst_in(Effect::Glint, over(lying.pos, 0.08), Vec3::Y, 1.0, tint);
        }

        let fighter = &self.combat.fighter;
        let mending = fighter.gear.vigil > 0.0
            && !fighter.is_dead()
            && fighter.health < fighter.max_health
            && self.combat.unnoticed();
        if mending && out.due(VIGIL, dt) {
            let aside = out.between(-VIGIL_ASIDE, VIGIL_ASIDE);
            let at = me + forward * BEFORE + forward.perp() * aside;
            let tint = colour(Enchant::Vigil.light());
            out.burst_in(Effect::Glint, over(at, LOW), Vec3::Y, 1.0, tint);
        }

        if !sighted {
            out.shown.clear();
        }
        for i in 0..out.shown.len() {
            let door = out.shown[i];
            if !near(door) || !out.due(GLIMMER, dt) {
                continue;
            }
            // Anywhere over the doorway, on the side it is seen from.
            let side = door + (me - door).clamp_length_max(0.3);
            let off = Vec2::new(out.between(-0.3, 0.3), out.between(-0.3, 0.3));
            let high = out.between(0.15, 1.1);
            let at = over(side + off, high);
            out.burst_in(Effect::Glint, at, Vec3::Y, 1.0, colour(SIGHT));
        }

        for e in self.combat.enemies.iter().filter(|e| e.is_returning()) {
            // It mends once it stands where it waits, and not on the way.
            let there = e.pos == e.prev_pos && e.health < e.stats.max_health;
            let seen = e.pos.distance_squared(me) < FAR * FAR;
            if there && seen && out.due(MENDING, dt) {
                out.mends(e.kind, e.pos);
            }
        }

        for e in self.combat.enemies.iter().filter(|e| e.is_marked()) {
            let seen = e.is_alive() && e.pos.distance_squared(me) < FAR * FAR;
            if seen && out.due(MARKED, dt) {
                let one = 1.0 / Effect::Raise.def().count;
                let at = over(e.pos, 1.5 * chest_height(e.kind));
                out.burst(Effect::Raise, at, Vec3::Y, one);
            }
        }

        for e in self.combat.enemies.iter().filter(|e| e.quickened > 0.0) {
            let seen = e.is_alive() && e.pos.distance_squared(me) < FAR * FAR;
            if seen && out.due(KEENED, dt) {
                let turn = Vec2::from_angle(out.between(0.0, std::f32::consts::TAU));
                let at = e.pos + turn * e.stats.radius;
                let one = 1.0 / Effect::Charm.def().count;
                let tint = colour(KEENED_LIGHT);
                out.burst_in(
                    Effect::Charm,
                    over(at, chest_height(e.kind)),
                    Vec3::Y,
                    one,
                    tint,
                );
            }
        }

        for e in &self.combat.enemies {
            let Mind::Performing { feat, .. } = e.mind else {
                continue;
            };
            // A blink is magic whoever does it; the rest only a caster's.
            let rate = match feat {
                Feat::Blink => BLINKING,
                _ if e.kind.spell().is_some() => GATHERING,
                _ => continue,
            };
            if e.pos.distance_squared(me) > FAR * FAR || !out.due(rate, dt) {
                continue;
            }
            match feat {
                Feat::Spell => {
                    let at = e.pos + e.facing() * e.stats.radius;
                    let one = 1.0 / Effect::Wisp.def().count;
                    out.burst(Effect::Wisp, over(at, chest_height(e.kind)), Vec3::Y, one);
                }
                Feat::Summons => {
                    let turn = out.between(0.0, std::f32::consts::TAU);
                    let at = e.pos + Vec2::from_angle(turn) * (e.stats.radius + 0.3);
                    let one = 1.0 / Effect::Raise.def().count;
                    out.burst(Effect::Raise, over(at, 0.05), Vec3::Y, one);
                }
                // From all round it, in to the middle of its body.
                Feat::Blink => {
                    let turn = Vec2::from_angle(out.between(0.0, std::f32::consts::TAU));
                    let middle = over(e.pos, chest_height(e.kind));
                    let off = over(turn * (e.stats.radius + BLINKING_FROM), 0.0);
                    let at = middle + off + Vec3::Y * out.between(-0.15, 0.15);
                    let one = 1.0 / Effect::Drawn.def().count;
                    let tint = colour(BLINKING_LIGHT);
                    out.burst_in(Effect::Drawn, at, middle - at, one, tint);
                }
                Feat::Slam
                | Feat::Lob
                | Feat::Hook
                | Feat::Keen
                | Feat::Dive
                | Feat::Erupt
                | Feat::Breath => {}
            }
        }
    }

    /// The sight elixir has shown the secret door at `door`: it glimmers
    /// while the elixir lasts.
    pub(crate) fn glimmer(&mut self, (x, y): (u32, u32)) {
        let middle = Vec2::new(x as f32 + 0.5, y as f32 + 0.5);
        self.particles.shown.push(middle);
    }

    /// A Powersurge taking a kill by magic: its violet drawn in from the
    /// last enemy slain, as it is heard.
    pub(crate) fn surge(&mut self) {
        let slain = self.events.iter().rev().find_map(|e| match *e {
            Event::EnemyDied { kind, pos, .. } => Some((pos, chest_height(kind))),
            _ => None,
        });
        let me = self.me();
        self.particles.draw_in(
            slain,
            1.0,
            crate::sound::SURGE_DELAY,
            2.0 * GIFT_ASIDE,
            linear(hud::SURGE.lit),
            &self.floor,
            &me,
        );
    }
}

#[cfg(test)]
mod tests;
