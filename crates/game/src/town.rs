//! [Town] (spec 4.1b): the safe hub between layers. Who stands in it and
//! what stands in it, the portals that join it to the dungeon (spec 4.1a),
//! and what the player can do there. The place itself is laid out by hand,
//! in [`dungeon::town`].

use std::f32::consts::{FRAC_PI_2, PI};

use dungeon::{Floor, Tile};
use engine::glam::Vec2;

use crate::{
    black_market, collision,
    grid::TileGrid,
    interact,
    inventory_ui::ScreenInput,
    run::FLOORS_PER_LAYER,
    shop::{Keeper, Stock},
    sound::{self, Listener},
    world::{Phase, Travel, Used, World},
};

/// What the place is called, until it has a name of its own.
pub const NAME: &str = "Town";

/// Someone in [Town] the player can deal with.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Role {
    /// Buys and sells consumables, weapons and armour.
    Merchant,
    /// Teaches the class's perks and skills, for coin.
    Trainer,
    /// Buys jewellery for far more than the merchant does, and sells it.
    Jeweller,
    /// The black market's trader, at the lane's dead end: there for a Thief
    /// and for nobody else ([`crate::black_market`]).
    Smuggler,
}

impl Role {
    #[cfg(test)]
    pub const ALL: [Role; 4] = [
        Role::Merchant,
        Role::Trainer,
        Role::Jeweller,
        Role::Smuggler,
    ];

    /// What the use key does with them, as the prompt says it.
    pub fn deal(self) -> &'static str {
        match self {
            Role::Merchant => "Trade",
            Role::Trainer => "Train",
            Role::Jeweller => "Sell jewellery",
            Role::Smuggler => "Black market",
        }
    }

    /// What they say to a Thief in place of trading, if they are one of the
    /// honest keepers. The trainer teaches anyone who pays.
    pub fn refusal(self) -> Option<&'static str> {
        match self {
            Role::Merchant => Some(black_market::MERCHANT_REFUSES),
            Role::Jeweller => Some(black_market::JEWELLER_REFUSES),
            Role::Trainer | Role::Smuggler => None,
        }
    }

    /// Whose goods and prices their trade screen shows, for those who
    /// trade.
    #[cfg(test)]
    pub fn keeper(self) -> Option<Keeper> {
        match self {
            Role::Merchant => Some(Keeper::Merchant),
            Role::Jeweller => Some(Keeper::Jeweller),
            Role::Smuggler => Some(Keeper::Smuggler),
            Role::Trainer => None,
        }
    }
}

/// One of the townsfolk, standing where they always stand.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Npc {
    pub role: Role,
    /// Ground position in tile units.
    pub pos: Vec2,
    /// Radians; 0 faces north, positive turns right (as the player's yaw).
    pub yaw: f32,
}

/// How close to the centre of one of the townsfolk the player's own centre
/// may come: they are solid, and this is their radius.
pub const NPC_RADIUS: f32 = 0.3;

/// A thing that stands in [Town] and is not the dungeon's: solid, never
/// smashed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum FixtureKind {
    /// The merchant's stall: a counter of goods under an awning. About one
    /// tile wide; its front faces the way its yaw points.
    Stall,
    /// The trainer's practice post: a battered wooden dummy on a stake.
    Dummy,
    /// An iron fire bowl on a stand, burning: it lights the place round it.
    Brazier,
    /// The town's well: a round stone kerb with a windlass under a little
    /// roof.
    Well,
    /// A lantern hung from a post, lit: the square's own light.
    Lantern,
    /// A two-wheeled cart left standing, its shafts on the ground. Its
    /// length lies along its yaw.
    Cart,
    /// A heap of barrels, crates and sacks.
    Stack,
    /// A plank bench. Whoever sat on it would face the way its yaw points.
    Bench,
    /// The jeweller's showcase: a table under a dark cloth, with trays of
    /// what glints. Its front faces the way its yaw points.
    Showcase,
}

impl FixtureKind {
    #[cfg(test)]
    pub const ALL: [FixtureKind; 9] = [
        FixtureKind::Stall,
        FixtureKind::Dummy,
        FixtureKind::Brazier,
        FixtureKind::Well,
        FixtureKind::Lantern,
        FixtureKind::Cart,
        FixtureKind::Stack,
        FixtureKind::Bench,
        FixtureKind::Showcase,
    ];

    /// The radius of the circle that keeps the player out of it.
    pub fn radius(self) -> f32 {
        match self {
            FixtureKind::Stall => 0.45,
            FixtureKind::Dummy => 0.22,
            FixtureKind::Brazier => 0.25,
            FixtureKind::Well => 0.45,
            FixtureKind::Lantern => 0.1,
            FixtureKind::Cart => 0.46,
            FixtureKind::Stack => 0.42,
            FixtureKind::Bench => 0.32,
            FixtureKind::Showcase => 0.4,
        }
    }
}

/// A fixture standing where it always stands.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Fixture {
    pub kind: FixtureKind,
    /// Ground position in tile units.
    pub pos: Vec2,
    /// Radians; 0 faces north, positive turns right.
    pub yaw: f32,
}

/// A portal between the dungeon and [Town] (spec 4.1a): a standing ring of
/// light the player steps up to and uses.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Portal {
    /// Ground position in tile units.
    pub pos: Vec2,
    /// Radians; the way its face looks.
    pub yaw: f32,
    /// Seconds since it opened: it tears open over [`PORTAL_OPEN_TIME`].
    /// One that is shutting runs the same seconds back down.
    pub age: f32,
    /// Whether a waystone called it up (spec 4.1c), where the player stood,
    /// and no boss left it: it leads to [Town] and back to this floor as it
    /// is left, and shuts behind whoever comes back by it.
    pub called: bool,
    /// Shutting: it closes as it opened, and then it is gone.
    pub shutting: bool,
}

/// Seconds a portal takes to open fully, and to shut again.
pub const PORTAL_OPEN_TIME: f32 = 1.2;

impl Portal {
    /// A portal standing at `pos`, its face looking along `yaw`, long open:
    /// one a boss left, or [Town]'s own.
    pub fn standing(pos: Vec2, yaw: f32) -> Self {
        Self {
            pos,
            yaw,
            age: PORTAL_OPEN_TIME,
            called: false,
            shutting: false,
        }
    }

    /// How far open it is, 0 to 1.
    pub fn open(&self) -> f32 {
        (self.age / PORTAL_OPEN_TIME).clamp(0.0, 1.0)
    }

    /// Begins to shut. It cannot be stepped through from now on.
    pub fn shut(&mut self) {
        self.shutting = true;
        self.age = self.age.min(PORTAL_OPEN_TIME);
    }

    /// `dt` seconds pass: it opens further, or shuts further. False once
    /// it has shut altogether and is gone.
    pub fn tick(&mut self, dt: f32) -> bool {
        if self.shutting {
            self.age -= dt;
            self.age > 0.0
        } else {
            self.age += dt;
            true
        }
    }
}

/// The radius of the circle that keeps the player out of a portal's ring
/// of stones: it is stepped through with the use key, not by walking.
pub const PORTAL_RADIUS: f32 = 0.45;
/// How near the player's centre must be to a portal's to step through it.
pub const PORTAL_REACH: f32 = 1.3;
/// How far the player can be from one of the townsfolk and still deal with
/// them: across the merchant's stall.
pub const NPC_REACH: f32 = 1.75;
/// A portal in the dungeon opens no nearer than this to the way down, to
/// anything solid or to where the boss fell (its loot lies there).
const PORTAL_CLEAR: f32 = 1.2;

/// The portal within the player's reach, if `portal` is open, is not
/// shutting, and the player at `pos` is near enough to step through.
pub fn portal_in_reach(portal: Option<&Portal>, pos: Vec2) -> bool {
    portal.is_some_and(|p| !p.shutting && p.open() >= 1.0 && p.pos.distance(pos) <= PORTAL_REACH)
}

/// Which of `npcs` the player at `pos`, looking along `forward`, is turned
/// to and near enough to deal with: nothing but the fixtures of the place
/// (their own stall) may stand between.
pub fn npc_in_reach(grid: &impl TileGrid, npcs: &[Npc], pos: Vec2, forward: Vec2) -> Option<Role> {
    interact::reaching_for(
        grid,
        pos,
        forward,
        NPC_REACH,
        npcs.iter().map(|n| (n.pos, NPC_RADIUS)),
    )
    .map(|i| npcs[i].role)
}

/// Where the portal opens on `floor` when its boss falls at `fell`: open
/// ground in the boss's own room, as near the middle of it as leaves the
/// way down, the `solids` (each a centre and a radius) and the fallen boss
/// well clear, and off every trap's plate. With no such place it opens
/// where the boss fell.
pub fn portal_spot(floor: &Floor, solids: &[(Vec2, f32)], fell: Vec2) -> Vec2 {
    let centre = |(x, y): (u32, u32)| Vec2::new(x as f32 + 0.5, y as f32 + 0.5);
    let room = floor
        .boss_room
        .and_then(|i| floor.rooms.get(i))
        .or_else(|| {
            floor.room_at(
                fell.x.floor().max(0.0) as u32,
                fell.y.floor().max(0.0) as u32,
            )
        });
    let Some(room) = room else {
        return fell;
    };
    let middle = Vec2::new(
        room.x as f32 + room.w as f32 / 2.0,
        room.y as f32 + room.h as f32 / 2.0,
    );
    let stairs = centre(floor.stairs);
    let mut best: Option<(f32, Vec2)> = None;
    for y in room.y..room.y + room.h {
        for x in room.x..room.x + room.w {
            let at = centre((x, y));
            let clear = floor.tile(x as i32, y as i32) == Tile::Floor
                && !collision::overlaps_wall(floor, at, PORTAL_RADIUS)
                && !crate::traps::on_a_plate(floor, at, PORTAL_RADIUS)
                && at.distance(stairs) >= PORTAL_CLEAR + 0.5
                && at.distance(fell) >= PORTAL_CLEAR
                && solids
                    .iter()
                    .all(|&(c, r)| c.distance(at) >= r + PORTAL_CLEAR);
            let d = at.distance(middle);
            if clear && best.is_none_or(|(least, _)| d < least) {
                best = Some((d, at));
            }
        }
    }
    best.map_or(fell, |(_, at)| at)
}

/// [Town] as it is laid out: the place, and where everything in it stands.
#[derive(Debug, Clone, PartialEq)]
pub struct Layout {
    pub floor: Floor,
    /// The portal down into the dungeon, open.
    pub portal: Portal,
    /// Where the player stands on arriving, and the way they face: into
    /// the hall, their back to the portal.
    pub arrival: Vec2,
    pub arrival_yaw: f32,
    pub npcs: Vec<Npc>,
    pub fixtures: Vec<Fixture>,
}

impl Layout {
    /// [Town], from [`dungeon::town`]: always the same.
    pub fn new() -> Self {
        use dungeon::Mark;
        let plan = dungeon::town();
        let centre = |(x, y): (u32, u32)| Vec2::new(x as f32 + 0.5, y as f32 + 0.5);
        // The merchant looks east across their stall into the square, the
        // trainer west; the portal and whoever arrives by it, south.
        let (north, east, south, west) = (0.0, FRAC_PI_2, PI, 3.0 * FRAC_PI_2);
        let fixtures = plan
            .marks
            .iter()
            .filter_map(|&(mark, tile)| {
                let (kind, yaw) = match mark {
                    Mark::Stall => (FixtureKind::Stall, east),
                    Mark::Dummy => (FixtureKind::Dummy, south),
                    Mark::Brazier => (FixtureKind::Brazier, north),
                    Mark::Well => (FixtureKind::Well, north),
                    Mark::Lantern => (FixtureKind::Lantern, north),
                    // Backed into the lane, its shafts towards the square.
                    Mark::Cart => (FixtureKind::Cart, north),
                    Mark::Stack => (FixtureKind::Stack, north),
                    // By the well, facing it.
                    Mark::Bench => (FixtureKind::Bench, north),
                    // Its front to the square, as the jeweller faces.
                    Mark::Showcase => (FixtureKind::Showcase, west),
                    Mark::Portal
                    | Mark::Arrival
                    | Mark::Merchant
                    | Mark::Trainer
                    | Mark::Jeweller
                    | Mark::Smuggler => return None,
                };
                Some(Fixture {
                    kind,
                    pos: centre(tile),
                    yaw,
                })
            })
            .collect();
        Self {
            portal: Portal::standing(centre(plan.one(Mark::Portal)), south),
            arrival: centre(plan.one(Mark::Arrival)),
            arrival_yaw: south,
            npcs: vec![
                Npc {
                    role: Role::Merchant,
                    pos: centre(plan.one(Mark::Merchant)),
                    yaw: east,
                },
                Npc {
                    role: Role::Trainer,
                    pos: centre(plan.one(Mark::Trainer)),
                    yaw: west,
                },
                // The jeweller looks west over the showcase, down the
                // length of the square.
                Npc {
                    role: Role::Jeweller,
                    pos: centre(plan.one(Mark::Jeweller)),
                    yaw: west,
                },
                // Behind the cart, their back to the wall, watching the
                // lane they would be come at by.
                Npc {
                    role: Role::Smuggler,
                    pos: centre(plan.one(Mark::Smuggler)),
                    yaw: north,
                },
            ],
            fixtures,
            floor: plan.floor,
        }
    }

    /// Everything in the place that is solid, each a centre and a radius:
    /// the people and the fixtures.
    pub fn solids(&self) -> Vec<(Vec2, f32)> {
        self.npcs
            .iter()
            .map(|n| (n.pos, NPC_RADIUS))
            .chain(self.fixtures.iter().map(|f| (f.pos, f.kind.radius())))
            .collect()
    }

    /// Where an open fire burns, and is heard: the braziers.
    pub fn fires(&self) -> impl Iterator<Item = Vec2> + '_ {
        self.fixtures
            .iter()
            .filter(|f| f.kind == FixtureKind::Brazier)
            .map(|f| f.pos)
    }
}

/// [Town] while the player is in it.
#[derive(Debug, Clone, PartialEq)]
pub struct Town {
    pub npcs: Vec<Npc>,
    pub fixtures: Vec<Fixture>,
    /// What the merchant has for sale this visit.
    pub stock: Stock,
    /// What the jeweller has for sale this visit.
    pub jewels: Stock,
    /// What the black market has for sale this visit: nothing but for a
    /// Thief.
    pub contraband: Stock,
    /// The depth the portal leads to: the first floor of the layer the
    /// player has yet to enter, or on a visit by waystone (spec 4.1c) the
    /// floor they came from.
    pub leads_to: u32,
    /// The lit windows of the houses round the square.
    pub windows: Vec<crate::town_mesh::Window>,
    /// Who greeted the player last, and when on the world's clock: nobody
    /// says hello twice in one breath.
    pub greeted: Option<(Role, f32)>,
}

/// Seconds before the same one of the townsfolk greets the player again.
pub const GREET_AGAIN: f32 = 8.0;
/// Seconds the trainer's bell waits for the coin paid for the lesson to be
/// heard first.
const LESSON_DELAY: f32 = 0.5;

/// Which layer the floor at `depth` belongs to, starting at 1.
fn layer_of(depth: u32) -> u32 {
    (depth.max(1) - 1) / FLOORS_PER_LAYER + 1
}

// [Town] and the portals in the running game.
impl World {
    /// Puts the player in [Town], in front of its portal, which leads to
    /// the floor at depth `leads_to`. The merchant lays out fresh goods,
    /// and the player is rested: health, mana and stamina are full again.
    pub fn enter_town(&mut self, leads_to: u32) {
        self.arrive_in_town(leads_to, false);
    }

    /// As [`World::enter_town`]. On a `visit`, by a waystone's portal from
    /// the floor at `leads_to`, the merchant's goods are that visit's own:
    /// not the ones laid out before the layer.
    pub(crate) fn arrive_in_town(&mut self, leads_to: u32, visit: bool) {
        let mut layout = Layout::new();
        let thief = crate::traits::shunned(&self.character);
        if !thief {
            layout.npcs.retain(|npc| npc.role != Role::Smuggler);
        }
        let leads_to = leads_to.max(1);
        let pitch = self.player.pitch;
        self.set_floor(layout.floor.clone());
        self.player = self.player.moved_to(layout.arrival, layout.arrival_yaw);
        self.player.pitch = pitch;
        // No sconces on the house fronts: braziers and lanterns light the
        // square.
        self.torches.clear();
        let mut places = sound::ambience::Places::of(&self.floor, &self.torches, 0);
        places.drips.clear();
        places.torches.extend(layout.fires());
        places.key ^= TOWN_KEY ^ u64::from(leads_to);
        self.places = places;
        self.combat.fixed = layout.solids();
        self.combat.fixed.push((layout.portal.pos, PORTAL_RADIUS));
        self.portal = Some(layout.portal);
        // What the trainer has to teach, in line with the level reached.
        crate::training::refresh(&mut self.character);
        // As they were picked and not as they are trained: a lesson taken
        // and a second visit must not change what is on a stall.
        let ch = &self.character;
        let class = crate::classes::Wearer::picked(ch.class, ch.run_trait, ch.specialty);
        let seed = self.run.seed;
        let mut goods = |keeper: Keeper| {
            if visit {
                keeper.for_call(seed, leads_to, class, &mut self.ids)
            } else {
                keeper.for_visit(seed, layer_of(leads_to), class, &mut self.ids)
            }
        };
        // The merchant's first, so they come out as they did before the
        // jeweller came to town.
        let stock = goods(Keeper::Merchant);
        let jewels = goods(Keeper::Jeweller);
        let contraband = if thief {
            goods(Keeper::Smuggler)
        } else {
            Stock::default()
        };
        self.town = Some(Town {
            npcs: layout.npcs,
            fixtures: layout.fixtures,
            stock,
            jewels,
            contraband,
            leads_to,
            windows: crate::town_mesh::windows(&dungeon::town()),
            greeted: None,
        });
        let fighter = &mut self.combat.fighter;
        fighter.health = fighter.max_health;
        fighter.mana = fighter.max_mana;
        fighter.stamina = fighter.max_stamina;
        // A place the character knows: all of it is on the map.
        self.explore_everything();
    }

    /// Takes the player out of [Town] and down to the floor its portal
    /// leads to: the first of the layer ahead, or on a visit by waystone
    /// the floor they came from, as they left it. Does nothing anywhere
    /// else.
    pub fn leave_town(&mut self) {
        let Some(town) = self.town.take() else {
            return;
        };
        if let Some(parked) = self.parked.take() {
            self.come_back(parked);
            return;
        }
        self.run.depth = town.leads_to.max(1);
        self.set_floor(self.run.generate_floor());
    }

    /// Opens a portal to [Town] on this floor, its boss having fallen at
    /// `fell`. It faces the player. One is enough: a second call changes
    /// nothing.
    pub(crate) fn open_portal(&mut self, fell: Vec2) {
        if self.portal.is_some() || self.town.is_some() {
            return;
        }
        let solids: Vec<(Vec2, f32)> = self.combat.solids().collect();
        let pos = portal_spot(&self.floor, &solids, fell);
        let toward = self.player.pos - pos;
        self.portal = Some(Portal {
            age: 0.0,
            ..Portal::standing(pos, toward.x.atan2(-toward.y))
        });
        self.combat.fixed.push((pos, PORTAL_RADIUS));
        self.notify("A portal opens");
        if let Some(cue) = sound::portal_open_cue(pos) {
            let me = Listener::of(&self.player);
            let hidden = !crate::combat::line_of_sight(&self.floor, me.pos, pos);
            self.sfx.play(cue, me, hidden);
        }
    }

    /// The use key's duties that belong to [Town] and the portals: step
    /// into the portal in reach, else turn to whoever of the townsfolk is
    /// in reach. `None` if neither is there to do.
    pub(crate) fn use_in_town(&mut self) -> Option<Used> {
        let me = Listener::of(&self.player);
        if portal_in_reach(self.portal.as_ref(), self.player.pos) {
            self.travel = match self.portal {
                _ if self.town.is_some() => Travel::FromTown,
                Some(portal) if portal.called => Travel::Visit,
                _ => Travel::ToTown,
            };
            self.phase = Phase::Leaving { t: 0.0 };
            if let Some(cue) = sound::portal_cue() {
                self.sfx.play(cue, me, false);
            }
            return Some(Used::Portal);
        }
        let now = self.time;
        let town = self.town.as_mut()?;
        let role = npc_in_reach(
            &self.floor,
            &town.npcs,
            self.player.pos,
            self.player.forward(),
        )?;
        let at = town.npcs.iter().find(|n| n.role == role).map(|n| n.pos);
        let fresh = town
            .greeted
            .is_none_or(|(who, when)| who != role || now - when >= GREET_AGAIN);
        if fresh {
            town.greeted = Some((role, now));
        }
        // An honest keeper has a word for a Thief, and nothing else.
        if crate::traits::shunned(&self.character)
            && let Some(refusal) = role.refusal()
        {
            self.notify(refusal);
            if fresh && let Some(cue) = at.and_then(sound::turned_away_cue) {
                self.sfx.play(cue, me, false);
            }
            return Some(Used::TurnedAway(role));
        }
        self.dealing = Some(role);
        self.shop.opened();
        self.jeweller.opened();
        self.smuggler.opened();
        self.trainer.opened();
        self.inventory_open = false;
        self.character_open = false;
        self.close_full_map();
        self.player.prev_pos = self.player.pos;
        if fresh && let Some(cue) = at.and_then(|at| sound::greet_cue(role, at)) {
            self.sfx.play(cue, me, false);
        }
        Some(Used::Dealt(role))
    }

    /// What the use key would do with the portal or the townsfolk right
    /// now, as a prompt.
    pub(crate) fn town_prompt(&self) -> Option<String> {
        if portal_in_reach(self.portal.as_ref(), self.player.pos) {
            return Some(match (&self.town, &self.parked) {
                // The run stands at the floor they came from all the while.
                (Some(_), Some(_)) => {
                    format!("E  Portal back to floor {}", self.run.floor_in_layer())
                }
                (Some(town), None) => format!("E  Portal to layer {}", layer_of(town.leads_to)),
                (None, _) => "E  Portal to town".to_string(),
            });
        }
        let town = self.town.as_ref()?;
        let role = npc_in_reach(
            &self.floor,
            &town.npcs,
            self.player.pos,
            self.player.forward(),
        )?;
        Some(format!("E  {}", role.deal()))
    }

    /// One tick of dealing with one of the townsfolk: their screen alone.
    /// Coin that changes hands is shown on the HUD and heard, and whatever
    /// was bought, sold or learned reaches the fight at once.
    pub(crate) fn tick_dealing(&mut self, input: &engine::InputState, dt: f32) {
        self.hold_still();
        let (Some(role), Some(town)) = (self.dealing, self.town.as_mut()) else {
            self.dealing = None;
            return;
        };
        self.character.health = self.combat.fighter.health.ceil().max(0.0) as u32;
        self.character.mana = self.combat.fighter.mana.max(0.0) as u32;
        let input = ScreenInput::from_input(input);
        let mut bartered = 0;
        let heard;
        let (close, spent, earned, trained) = match role {
            Role::Merchant => {
                let out = self
                    .shop
                    .update(&mut self.character, &mut town.stock, &input, dt);
                bartered = out.bartered;
                heard = out.heard;
                (out.close, out.spent, out.earned, false)
            }
            Role::Jeweller => {
                let out = self
                    .jeweller
                    .update(&mut self.character, &mut town.jewels, &input, dt);
                bartered = out.bartered;
                heard = out.heard;
                (out.close, out.spent, out.earned, false)
            }
            Role::Smuggler => {
                let goods = &mut town.contraband;
                let out = self.smuggler.update(&mut self.character, goods, &input, dt);
                heard = out.heard;
                (out.close, out.spent, out.earned, false)
            }
            Role::Trainer => {
                let out = self.trainer.update(&mut self.character, &input, dt);
                heard = out.heard;
                (out.close, out.spent, 0, out.trained)
            }
        };
        self.touched = heard;
        let whole = |coin: u64| i64::try_from(coin).unwrap_or(i64::MAX);
        self.coin_feed
            .note(whole(earned).saturating_sub(whole(spent)));
        let me = Listener::of(&self.player);
        // Treasure chinks on the counter as coin does.
        let moved = spent.saturating_add(earned).saturating_add(bartered);
        if moved > 0
            && let Some(cue) = sound::coins_cue(moved)
        {
            self.sfx.play(cue, me, false);
        }
        if trained && let Some(cue) = sound::train_cue() {
            self.sfx.play(cue.delay(LESSON_DELAY), me, false);
        }
        if close {
            self.dealing = None;
        }
        self.apply_gear();
    }
}

/// Tells [Town]'s sounds from any floor's.
const TOWN_KEY: u64 = 0x0074_6f77_6e00_0000;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{player, run::Run};

    #[test]
    fn everything_in_town_stands_clear_of_the_walls_and_of_each_other() {
        let town = Layout::new();
        let solids = town.solids();
        assert_eq!(solids.len(), Role::ALL.len() + town.fixtures.len());
        assert_eq!(town.fixtures.len(), 15);
        for (i, &(at, r)) in solids.iter().enumerate() {
            assert!(!collision::overlaps_wall(&town.floor, at, r), "{at:?}");
            for &(other, s) in &solids[i + 1..] {
                assert!(at.distance(other) >= r + s, "{at:?} and {other:?} overlap");
            }
        }
        for kind in FixtureKind::ALL {
            assert!(town.fixtures.iter().any(|f| f.kind == kind), "{kind:?}");
            assert!(kind.radius() < 0.5, "a fixture keeps to its own tile");
        }
        assert_eq!(town.fires().count(), 2);
        let lanterns = town
            .fixtures
            .iter()
            .filter(|f| f.kind == FixtureKind::Lantern)
            .count();
        assert_eq!(lanterns, 4);
        // The player arrives on open ground, clear of everything solid and
        // out of the portal's reach, so one press of the use key cannot
        // send them straight back down.
        for &(at, r) in &solids {
            assert!(town.arrival.distance(at) > r + player::RADIUS);
        }
        assert!(town.portal.open() >= 1.0);
        assert!(!portal_in_reach(Some(&town.portal), town.arrival));
        assert!(portal_in_reach(
            Some(&town.portal),
            town.portal.pos + Vec2::Y
        ));
    }

    #[test]
    fn a_portal_cannot_be_taken_until_it_is_open_and_near() {
        let mut portal = Portal {
            age: 0.0,
            ..Portal::standing(Vec2::new(5.5, 5.5), 0.0)
        };
        let near = portal.pos + Vec2::X;
        assert_eq!(portal.open(), 0.0);
        assert!(!portal_in_reach(Some(&portal), near), "still opening");
        portal.age = PORTAL_OPEN_TIME;
        assert!(portal_in_reach(Some(&portal), near));
        assert!(!portal_in_reach(Some(&portal), portal.pos + Vec2::X * 2.0));
        assert!(!portal_in_reach(None, near));
        // One that is shutting cannot be taken, and is soon gone.
        portal.shut();
        assert!(!portal_in_reach(Some(&portal), near));
        assert!(portal.tick(PORTAL_OPEN_TIME / 2.0));
        assert!(portal.open() < 1.0 && portal.open() > 0.0);
        assert!(!portal.tick(PORTAL_OPEN_TIME / 2.0), "shut and gone");
    }

    #[test]
    fn the_townsfolk_are_dealt_with_from_in_front_of_them() {
        let town = Layout::new();
        let reach = |pos: Vec2, forward: Vec2| npc_in_reach(&town.floor, &town.npcs, pos, forward);
        let stall = town
            .fixtures
            .iter()
            .find(|f| f.kind == FixtureKind::Stall)
            .unwrap();
        // At the front of the stall, as close as it lets the player come,
        // facing the merchant across it.
        let front = stall.pos + Vec2::X * (stall.kind.radius() + player::RADIUS + 0.02);
        assert_eq!(reach(front, Vec2::NEG_X), Some(Role::Merchant));
        assert_eq!(reach(front, Vec2::X), None, "back turned");
        assert_eq!(reach(front + Vec2::X * 1.5, Vec2::NEG_X), None, "too far");
        let trainer = town.npcs.iter().find(|n| n.role == Role::Trainer).unwrap();
        let before = trainer.pos + Vec2::NEG_X;
        assert_eq!(reach(before, Vec2::X), Some(Role::Trainer));
        assert_eq!(reach(town.arrival, Vec2::Y), None);
    }

    #[test]
    fn a_boss_floors_portal_opens_on_open_ground_clear_of_everything() {
        for seed in 1..=24u64 {
            for depth in [5, 10, 15] {
                let floor = Run::at_depth(seed, depth).generate_floor();
                let mut combat = crate::combat::Combat::new();
                combat.populate(&floor, seed);
                let torches = crate::torches::place(&floor, seed);
                combat.props = crate::decor::place(&floor, &torches, seed).props;
                let solids: Vec<_> = combat.solids().collect();
                let boss = combat
                    .enemies
                    .iter()
                    .find(|e| e.kind.is_boss())
                    .expect("a boss floor has its boss");
                let at = portal_spot(&floor, &solids, boss.pos);
                let c = format!("seed {seed} depth {depth}: {at:?}");
                assert_eq!(at, portal_spot(&floor, &solids, boss.pos), "{c}");
                assert_eq!(
                    floor.tile(at.x.floor() as i32, at.y.floor() as i32),
                    Tile::Floor
                );
                let room = &floor.rooms[floor.boss_room.unwrap()];
                assert!(room.contains(at.x as u32, at.y as u32), "{c}");
                let stairs = Vec2::new(floor.stairs.0 as f32 + 0.5, floor.stairs.1 as f32 + 0.5);
                assert!(at.distance(stairs) > PORTAL_REACH, "{c}: on the way down");
                assert!(at.distance(boss.pos) >= PORTAL_CLEAR, "{c}: on the body");
                for &(solid, r) in &solids {
                    assert!(at.distance(solid) >= r + PORTAL_CLEAR, "{c}");
                }
            }
        }
    }

    #[test]
    fn with_nowhere_clear_the_portal_opens_where_the_boss_fell() {
        let floor = Run::at_depth(3, 5).generate_floor();
        let room = floor.rooms[floor.boss_room.unwrap()];
        let middle = Vec2::new(room.x as f32 + 0.5, room.y as f32 + 0.5);
        // One solid so big nothing in the room is clear of it.
        let crowd = [(middle, 100.0)];
        assert_eq!(portal_spot(&floor, &crowd, middle), middle);
    }
}

/// [Town] and the portals in a running game.
#[cfg(test)]
mod in_the_world {
    use super::*;
    use crate::{
        combat::EnemyKind,
        player::Player,
        run::Run,
        world::{ATTACK_KEYS, DEATH_PAUSE, FADE_TIME, USE_KEY},
    };
    use engine::{InputState, KeyCode, Ui, glam::Vec3};

    const DT: f32 = 1.0 / 60.0;

    /// Ticks `world` `n` times with `keys` pressed on the first and held.
    fn ticks(world: &mut World, keys: &[KeyCode], n: u32) {
        let mut input = InputState::default();
        for &key in keys {
            input.key(key, true);
        }
        for _ in 0..n {
            world.tick(&input, DT);
            input.end_tick();
        }
    }

    fn in_town(seed: u64) -> World {
        let mut world = World::new(Run::new(seed));
        world.enter_town(1);
        world
    }

    /// As [`in_town`], for a Rogue whose trait is Thief.
    fn thief_in_town(seed: u64) -> World {
        let thief = Some(crate::traits::Trait::Thief);
        let mut world = World::with_trait(Run::new(seed), crate::items::Class::Rogue, thief);
        world.enter_town(1);
        world
    }

    /// Stands the player in front of the town's portal, in reach.
    fn at_the_portal(world: &mut World) {
        let portal = world.portal.expect("a portal is open");
        world.player = Player::new(portal.pos + Vec2::Y * 0.9, 0.0);
    }

    /// Stands the player before one of the townsfolk, facing them.
    fn before(world: &mut World, role: Role) {
        let npc = *world
            .town
            .as_ref()
            .unwrap()
            .npcs
            .iter()
            .find(|n| n.role == role)
            .unwrap();
        let (s, c) = npc.yaw.sin_cos();
        let facing = Vec2::new(s, -c);
        // Across the stall from the merchant and the showcase from the
        // jeweller; an arm's length from the trainer.
        let back = if role.keeper().is_some() { 1.75 } else { 1.0 };
        let pos = npc.pos + facing * back;
        world.player = Player::new(pos, (-facing).x.atan2(facing.y));
        assert!((world.player.forward() + facing).length() < 1e-4);
    }

    /// The whole of the fade out and the arrival.
    fn through_the_fade(world: &mut World) {
        ticks(world, &[], (2.0 * FADE_TIME / DT).ceil() as u32 + 2);
    }

    #[test]
    fn the_town_is_safe_lit_and_known() {
        let mut world = in_town(3);
        let town = world.town.as_ref().expect("in town");
        assert_eq!(town.leads_to, 1);
        assert_eq!((town.npcs.len(), town.fixtures.len()), (3, 15));
        assert!(!town.stock.items.is_empty(), "the merchant has goods");
        assert!(!town.jewels.items.is_empty(), "the jeweller has goods");
        assert_eq!(world.floor.kind, dungeon::FloorKind::Town);
        assert!(world.combat.enemies.is_empty() && world.combat.chests.is_empty());
        assert!(world.combat.props.is_empty() && world.litter.is_empty());
        // Three people, fifteen fixtures and the portal's stones.
        assert_eq!(world.combat.fixed.len(), 19);
        assert!(world.ground.items().is_empty());
        assert!(world.torches.is_empty(), "no sconces on the house fronts");
        assert!(world.places.drips.is_empty());
        assert_eq!(world.places.torches.len(), 2, "the braziers are heard");
        assert_eq!(world.floor_label(), NAME);
        assert!(world.floor_kind_label().is_some());
        // All of it is on the map from the start.
        let known = world.explored.clone();
        world.explore_everything();
        assert_eq!(world.explored, known);
        // Nothing happens to someone who just stands there, and they earn
        // nothing for it.
        let (health, level) = (world.combat.fighter.health, world.character.level);
        ticks(&mut world, &[], 600);
        assert_eq!(world.phase, Phase::Playing);
        assert_eq!(world.combat.fighter.health, health);
        assert_eq!((world.character.level, world.character.xp), (level, 0));
        assert_eq!(world.kills, 0);
        // It is brighter than the dungeon, and it draws.
        let lit = world.frame_params(1.0).lighting;
        assert_eq!(lit.ambient, crate::world::TOWN_AMBIENT);
        assert!(lit.ambient.length() > crate::world::AMBIENT.length());
        assert!(lit.fog_end > crate::world::FOG_END);
        // It is under the open sky, which distance fades into, and the
        // sky goes dark with everything else when the view fades.
        let sky = lit.sky.expect("the town has a sky");
        // It is the town's sky, with its cloud moved on by the time spent
        // standing there.
        assert!(sky.cloud_drift > 0.0);
        assert_eq!(
            engine::Sky {
                cloud_drift: 0.0,
                ..sky
            },
            crate::world::TOWN_SKY
        );
        assert!(sky.cloud > 0.0 && sky.moon_ring > 0.0);
        assert_eq!(lit.fog_color, sky.horizon);
        assert!(sky.light.length() > 0.0 && sky.moon_dir.y > 0.0);
        world.phase = Phase::Leaving {
            t: crate::world::FADE_TIME,
        };
        let dark = world.frame_params(1.0).lighting;
        assert_eq!(dark.fog_color, Vec3::ZERO);
        assert_eq!(dark.sky.unwrap().light, Vec3::ZERO);
        world.phase = Phase::Playing;
        // The dungeon is not.
        let below = World::new(Run::new(3));
        assert_eq!(below.frame_params(1.0).lighting.sky, None);
        let mut ui = Ui::new(1280, 720);
        world.draw_ui(&mut ui);
        assert!(!ui.is_empty());
    }

    #[test]
    fn the_town_is_the_same_whatever_the_run() {
        let (a, b) = (in_town(1), in_town(99));
        assert_eq!(a.floor, b.floor);
        assert_eq!(a.torches, b.torches);
        assert_eq!(a.player, b.player);
        assert_eq!(a.portal, b.portal);
        let (a, b) = (a.town.unwrap(), b.town.unwrap());
        assert_eq!((a.npcs, a.fixtures), (b.npcs, b.fixtures));
    }

    #[test]
    fn arriving_in_town_rests_the_player() {
        let mut world = World::new(Run::at_depth(2, 5));
        let fighter = &mut world.combat.fighter;
        (fighter.health, fighter.mana, fighter.stamina) = (3.0, 0.0, 1.0);
        world.enter_town(6);
        let fighter = &world.combat.fighter;
        assert_eq!(fighter.health, fighter.max_health);
        assert_eq!(fighter.mana, fighter.max_mana);
        assert_eq!(fighter.stamina, fighter.max_stamina);
    }

    #[test]
    fn the_people_and_fixtures_of_the_town_are_solid() {
        let mut world = in_town(1);
        let solids = world.combat.fixed.clone();
        for &(at, radius) in &solids {
            // Walk at it for two seconds from every side there is room to
            // start from.
            let mut tried = 0;
            for (dir, yaw) in [
                (Vec2::X, 3.0 * FRAC_PI_2),
                (Vec2::NEG_X, FRAC_PI_2),
                (Vec2::Y, 0.0),
                (Vec2::NEG_Y, PI),
            ] {
                let from = at + dir * 1.2;
                let room = !collision::overlaps_wall(&world.floor, from, crate::player::RADIUS)
                    && solids
                        .iter()
                        .all(|&(c, r)| c.distance(from) >= r + crate::player::RADIUS);
                if !room {
                    continue;
                }
                tried += 1;
                world.player = Player::new(from, yaw);
                ticks(&mut world, &[KeyCode::KeyW], 120);
                let gap = world.player.pos.distance(at);
                assert!(
                    gap >= radius + crate::player::RADIUS - 1e-3,
                    "walked into what stands at {at:?}: {gap}"
                );
            }
            assert!(tried > 0, "no way to walk at what stands at {at:?}");
        }
    }

    #[test]
    fn the_towns_portal_leads_to_the_first_floor_of_the_layer_ahead() {
        for (leads_to, layer) in [(1, 1), (6, 2), (11, 3)] {
            let mut world = World::new(Run::at_depth(7, leads_to.max(2) - 1));
            world.enter_town(leads_to);
            // Out of reach on arrival: nothing to prompt, nothing to use.
            assert_eq!(world.prompt(), None);
            assert_eq!(world.use_key(), Used::Nothing);
            at_the_portal(&mut world);
            let prompt = world.prompt().expect("the portal prompts");
            assert!(prompt.ends_with(&format!("layer {layer}")), "{prompt}");
            ticks(&mut world, &[USE_KEY], 1);
            assert!(matches!(world.phase, Phase::Leaving { .. }));
            assert_eq!(world.travel, Travel::FromTown);
            assert!(world.town.is_some(), "still in town as it fades");
            through_the_fade(&mut world);
            assert_eq!(world.phase, Phase::Playing);
            assert!(world.town.is_none() && world.portal.is_none());
            assert!(world.combat.fixed.is_empty());
            assert_eq!(world.run.depth, leads_to);
            assert_eq!(world.run.layer(), layer);
            assert_eq!(world.run.floor_in_layer(), 1);
            assert_eq!(world.floor, Run::at_depth(7, leads_to).generate_floor());
            assert!(!world.combat.enemies.is_empty());
            assert_ne!(world.floor_label(), NAME);
        }
    }

    /// Leaves only the boss on a boss floor, all but dead, and has the
    /// player cut it down.
    fn slay_the_boss(world: &mut World) {
        world.combat.enemies.retain(|e| e.kind == EnemyKind::Lord);
        let boss = &mut world.combat.enemies[0];
        boss.health = 0.5;
        let at = boss.pos;
        world.player = Player::new(at + Vec2::Y * 0.9, 0.0);
        let mut input = InputState::default();
        for i in 0..240 {
            input.key(ATTACK_KEYS[0], i % 2 == 0);
            world.tick(&input, DT);
            input.end_tick();
            if world.portal.is_some() {
                return;
            }
        }
        panic!("the boss never fell");
    }

    #[test]
    fn a_fallen_boss_leaves_a_portal_to_town_and_the_stairs_still_go_down() {
        let mut world = World::new(Run::at_depth(4, 5));
        assert!(world.portal.is_none());
        slay_the_boss(&mut world);
        let portal = world.portal.expect("the boss left a portal");
        assert_eq!(portal.age, 0.0);
        assert_eq!(world.combat.fixed, [(portal.pos, PORTAL_RADIUS)]);
        assert_eq!(world.notice(), Some("A portal opens"));
        // It takes a moment to open, and cannot be taken until it has.
        world.combat.enemies.clear();
        world.player = Player::new(portal.pos + Vec2::Y * 0.9, 0.0);
        ticks(&mut world, &[], 1);
        if world
            .ground
            .in_reach(&world.floor, world.player.pos, Vec2::NEG_Y)
            .is_none()
        {
            assert_eq!(world.prompt(), None);
        }
        ticks(&mut world, &[], (PORTAL_OPEN_TIME / DT).ceil() as u32 + 1);
        assert!(world.portal.unwrap().open() >= 1.0);
        // The stairs are open too: the portal is a choice, not the only way.
        assert!(!world.combat.boss_alive());
        let mut down = World::new(Run::at_depth(4, 5));
        down.combat.enemies.clear();
        let stairs = down.floor.stairs;
        down.player = Player::new(Vec2::new(stairs.0 as f32 + 0.5, stairs.1 as f32 + 0.5), 0.0);
        assert_eq!(down.use_key(), Used::Stairs);
        through_the_fade(&mut down);
        assert_eq!(down.run.depth, 6);
        assert!(down.town.is_none());

        // Through the portal is the town, and its portal leads on down.
        world.ground.clear();
        assert_eq!(world.prompt().as_deref(), Some("E  Portal to town"));
        assert_eq!(world.use_key(), Used::Portal);
        assert_eq!(world.travel, Travel::ToTown);
        through_the_fade(&mut world);
        assert_eq!(world.phase, Phase::Playing);
        let town = world.town.as_ref().expect("in town");
        assert_eq!(town.leads_to, 6);
        assert_eq!(world.run.depth, 5, "the run has not moved on yet");
        at_the_portal(&mut world);
        assert_eq!(world.use_key(), Used::Portal);
        through_the_fade(&mut world);
        assert_eq!((world.run.depth, world.run.layer()), (6, 2));
    }

    #[test]
    fn a_second_boss_death_opens_no_second_portal_and_the_town_none_at_all() {
        let mut world = World::new(Run::at_depth(4, 5));
        world.open_portal(world.player.pos);
        let first = world.portal;
        assert!(first.is_some());
        world.open_portal(world.player.pos + Vec2::X);
        assert_eq!(world.portal, first);
        // Going down the stairs leaves it behind.
        world.set_floor(Run::at_depth(4, 6).generate_floor());
        assert!(world.portal.is_none());
        let mut town = in_town(1);
        let own = town.portal;
        town.open_portal(town.player.pos);
        assert_eq!(town.portal, own);
    }

    #[test]
    fn the_use_key_turns_to_the_townsfolk_and_their_screens_take_over() {
        for role in Role::ALL {
            let mut world = match role {
                Role::Smuggler => thief_in_town(5),
                _ => in_town(5),
            };
            before(&mut world, role);
            assert_eq!(world.prompt(), Some(format!("E  {}", role.deal())));
            ticks(&mut world, &[USE_KEY], 1);
            assert_eq!(world.dealing, Some(role));
            // The world waits while they deal: time passes, nobody moves,
            // and Escape closes the screen and does not pause.
            let stood = world.player.pos;
            ticks(&mut world, &[KeyCode::KeyW], 30);
            assert_eq!(world.player.pos, stood);
            assert_eq!(world.dealing, Some(role));
            let mut ui = Ui::new(1280, 720);
            world.draw_ui(&mut ui);
            ticks(&mut world, &[KeyCode::Escape], 1);
            assert_eq!(world.dealing, None);
            assert!(!world.pause.open);
            // With no screen up, Escape pauses as anywhere.
            ticks(&mut world, &[KeyCode::Escape], 1);
            assert!(world.pause.open);
        }
    }

    #[test]
    fn a_thief_is_turned_away_by_the_honest_and_dealt_with_in_the_lane() {
        // For anyone else nobody stands there.
        let plain = in_town(5);
        let town = plain.town.as_ref().unwrap();
        assert!(town.npcs.iter().all(|n| n.role != Role::Smuggler));
        assert!(town.contraband.items.is_empty());
        let mut world = thief_in_town(5);
        let town = world.town.as_ref().unwrap();
        assert!(town.npcs.iter().any(|n| n.role == Role::Smuggler));
        assert!(!town.contraband.items.is_empty());
        assert_eq!(world.combat.fixed.len(), plain.combat.fixed.len() + 1);
        for role in [Role::Merchant, Role::Jeweller] {
            before(&mut world, role);
            assert!(world.prompt().is_some());
            assert_eq!(world.use_key(), Used::TurnedAway(role));
            assert_eq!(
                world.dealing, None,
                "{role:?} trades with nobody of the sort"
            );
            assert_eq!(world.notice(), role.refusal());
        }
        // The trainer asks nothing but the price.
        before(&mut world, Role::Trainer);
        assert_eq!(world.use_key(), Used::Dealt(Role::Trainer));
        ticks(&mut world, &[KeyCode::Escape], 1);
        // Something out of the lane: bought, paid for and in the pack.
        before(&mut world, Role::Smuggler);
        assert_eq!(world.prompt().as_deref(), Some("E  Black market"));
        assert_eq!(world.use_key(), Used::Dealt(Role::Smuggler));
        world.character.currency = 10_000;
        let goods = world.town.as_ref().unwrap().contraband.items.len();
        ticks(&mut world, &[KeyCode::Enter], 1);
        assert_eq!(
            world.town.as_ref().unwrap().contraband.items.len(),
            goods - 1
        );
        assert!(world.character.currency < 10_000);
        let mut ui = Ui::new(1280, 720);
        world.draw_ui(&mut ui);
        assert!(!ui.is_empty());
        // They stand out of the light, out of sight of the square.
        let town = world.town.as_ref().unwrap();
        let npc = town.npcs.iter().find(|n| n.role == Role::Smuggler).unwrap();
        for lit in &town.fixtures {
            if matches!(lit.kind, FixtureKind::Lantern | FixtureKind::Brazier) {
                assert!(lit.pos.distance(npc.pos) > 3.0);
            }
        }
        let arrival = Layout::new().arrival;
        let seen = crate::combat::line_of_sight(&world.floor, arrival + Vec2::X * 4.0, npc.pos);
        assert!(!seen, "seen from the square");
    }

    #[test]
    fn the_townsfolk_greet_once_and_not_again_in_the_same_breath() {
        let mut world = in_town(5);
        before(&mut world, Role::Merchant);
        ticks(&mut world, &[USE_KEY], 1);
        let first = world.town.as_ref().unwrap().greeted;
        assert!(matches!(first, Some((Role::Merchant, _))));
        // Closed and opened again at once: the same greeting stands.
        ticks(&mut world, &[KeyCode::Escape], 1);
        ticks(&mut world, &[USE_KEY], 1);
        assert_eq!(world.dealing, Some(Role::Merchant));
        assert_eq!(world.town.as_ref().unwrap().greeted, first);
        // After a while they say it again; the other one always does.
        ticks(&mut world, &[KeyCode::Escape], 1);
        ticks(&mut world, &[], (GREET_AGAIN / DT).ceil() as u32 + 1);
        ticks(&mut world, &[USE_KEY], 1);
        let second = world.town.as_ref().unwrap().greeted;
        assert!(second.unwrap().1 > first.unwrap().1);
        ticks(&mut world, &[KeyCode::Escape], 1);
        before(&mut world, Role::Trainer);
        ticks(&mut world, &[USE_KEY], 1);
        let third = world.town.as_ref().unwrap().greeted;
        assert!(matches!(third, Some((Role::Trainer, _))));
    }

    #[test]
    fn buying_and_selling_at_the_stall_moves_coin_and_goods() {
        let mut world = in_town(5);
        world.character.currency = 1000;
        before(&mut world, Role::Merchant);
        ticks(&mut world, &[USE_KEY], 1);
        let stock = &world.town.as_ref().unwrap().stock;
        let (first, goods) = (stock.items[0].clone(), stock.items.len());
        let price = crate::shop::buy_price(&first);
        assert!(price > 0 && price <= 1000);
        // Enter buys what is selected: the first of the goods.
        ticks(&mut world, &[KeyCode::Enter], 1);
        assert_eq!(world.character.currency, 1000 - price);
        assert_eq!(world.town.as_ref().unwrap().stock.items.len(), goods - 1);
        assert!(
            world
                .character
                .inventory
                .items()
                .any(|(_, item)| item.id == first.id),
            "what was bought is carried"
        );
        assert_eq!(world.coin_feed.change, -(price as i64));
        // Across to the player's own things, and Enter sells one back.
        ticks(&mut world, &[KeyCode::Space], 1);
        let before_sale = world.character.currency;
        ticks(&mut world, &[KeyCode::Enter], 1);
        let stock = &world.town.as_ref().unwrap().stock;
        assert_eq!(stock.items.len(), goods - 1);
        if let Some(sold) = stock.sold.first() {
            let paid = crate::shop::sell_price(sold);
            assert_eq!(world.character.currency, before_sale + paid);
            assert!(paid < crate::shop::buy_price(sold), "no coin from nothing");
        } else {
            // The selection was on an empty cell: nothing changed hands.
            assert_eq!(world.character.currency, before_sale);
        }
        // The goods are the merchant's for this visit: leaving the screen
        // and coming back finds them as they were left.
        let left = world.town.as_ref().unwrap().stock.clone();
        ticks(&mut world, &[KeyCode::Escape], 1);
        ticks(&mut world, &[USE_KEY], 1);
        assert_eq!(world.town.as_ref().unwrap().stock, left);
    }

    #[test]
    fn the_jeweller_buys_a_valuable_for_far_more_than_the_merchant_would() {
        let mut world = in_town(5);
        // A gold goblet in the first cell of the pack, where the trade
        // screen's selection starts on the player's side.
        let goblet = {
            let mut rng = crate::rng::Rng::new(4);
            let mut smith =
                crate::loot::Smith::new(&mut rng, &mut world.ids, world.character.class, 1);
            smith.valuable_of(crate::items::Valuable::Goblet, crate::items::Rarity::Rare)
        };
        let pack: Vec<_> = (0..crate::items::BACKPACK_SIZE)
            .map(crate::items::Place::Backpack)
            .collect();
        for &cell in &pack {
            let _ = world.character.inventory.take(cell);
        }
        assert_eq!(world.character.inventory.add(goblet.clone()), Ok(pack[0]));
        let (poor, dear) = (
            crate::shop::Keeper::Merchant.sell_price(&goblet).unwrap(),
            crate::shop::Keeper::Jeweller.sell_price(&goblet).unwrap(),
        );
        assert!(dear >= 4 * poor && poor > 0, "{poor} against {dear}");
        let coin = world.character.currency;
        before(&mut world, Role::Jeweller);
        assert_eq!(world.prompt(), Some("E  Sell jewellery".to_string()));
        ticks(&mut world, &[USE_KEY], 1);
        assert_eq!(world.dealing, Some(Role::Jeweller));
        let goods = world.town.as_ref().unwrap().jewels.items.len();
        // Across to the player's own things, and Enter sells it.
        ticks(&mut world, &[KeyCode::Space], 1);
        ticks(&mut world, &[KeyCode::Enter], 1);
        assert_eq!(world.character.currency, coin + dear);
        assert_eq!(world.coin_feed.change, dear as i64);
        assert!(world.character.inventory.get(pack[0]).is_none());
        // The jeweller has it to be bought back, not the merchant.
        let town = world.town.as_ref().unwrap();
        assert_eq!(town.jewels.items.len(), goods);
        assert_eq!(town.jewels.sold, [goblet]);
        assert!(town.stock.sold.is_empty());
        // A sword is not the jeweller's trade: it stays, and nothing is
        // paid.
        let sword = town
            .stock
            .items
            .iter()
            .find(|i| !i.is_consumable() && i.light().is_none());
        let sword = sword.expect("the merchant has gear").clone();
        assert!(crate::shop::Keeper::Jeweller.sell_price(&sword).is_none());
        assert_eq!(world.character.inventory.add(sword.clone()), Ok(pack[0]));
        let coin = world.character.currency;
        ticks(&mut world, &[KeyCode::Enter], 1);
        assert_eq!(world.character.currency, coin);
        assert_eq!(world.character.inventory.get(pack[0]), Some(&sword));
    }

    #[test]
    fn a_lesson_paid_for_is_felt_in_the_fight_at_once() {
        for class in crate::items::Class::ALL {
            let mut world = World::with_class(Run::new(5), class);
            world.enter_town(1);
            let defs = crate::training::catalogue(class);
            assert!(!defs.is_empty());
            let price = crate::training::price(&world.character, &defs[0]);
            // Not at level 1: nothing is ready, and coin alone buys nothing.
            world.character.currency = price;
            before(&mut world, Role::Trainer);
            ticks(&mut world, &[USE_KEY], 1);
            ticks(&mut world, &[KeyCode::Enter], 1);
            assert_eq!(world.character.currency, price);
            ticks(&mut world, &[KeyCode::Escape], 1);
            // At the level for it, the same coin buys it.
            while world.character.level < defs[0].level {
                world.gain_xp(world.character.xp_for_next_level());
            }
            let was = (world.combat.fighter.clone(), world.character.max_health());
            ticks(&mut world, &[USE_KEY], 1);
            ticks(&mut world, &[KeyCode::Enter], 1);
            assert_eq!(world.character.currency, 0, "{class:?}");
            assert_eq!(
                world.character.perks[0].state,
                crate::items::PerkState::Trained
            );
            assert_eq!(world.coin_feed.change, -(price as i64));
            let now = (world.combat.fighter.clone(), world.character.max_health());
            assert_ne!(was, now, "{class:?}: the first perk changed nothing");
            // Learned for good: a second Enter neither charges nor undoes it.
            world.character.currency = price;
            ticks(&mut world, &[KeyCode::Enter], 1);
            assert_eq!(world.character.currency, price);
        }
    }

    #[test]
    fn nobody_deals_with_the_townsfolk_from_behind_or_from_afar() {
        let mut world = in_town(5);
        assert_eq!(world.use_key(), Used::Nothing, "from where they arrive");
        before(&mut world, Role::Trainer);
        world.player.yaw += PI;
        assert_eq!(world.prompt(), None);
        assert_eq!(world.use_key(), Used::Nothing);
        assert_eq!(world.dealing, None);
    }

    #[test]
    fn coin_earned_goes_in_the_purse_and_on_the_hud() {
        let mut world = World::new(Run::new(1));
        world.earn(0);
        assert_eq!(world.coin_feed, crate::purse::CoinFeed::default());
        world.earn(12);
        world.earn(30);
        assert_eq!(world.character.currency, 42);
        assert_eq!(world.coin_feed.change, 42);
        world.character.currency = u64::MAX - 1;
        world.earn(u64::MAX);
        assert_eq!(
            world.character.currency,
            u64::MAX,
            "a purse never overflows"
        );
    }

    #[test]
    fn a_twentieth_of_the_coin_passes_to_the_next_run_and_nothing_else() {
        let mut world = World::new(Run::at_depth(8, 3));
        world.character.currency = 1000;
        world.gain_xp(5000);
        assert!(world.character.level > 1);
        let (class, seed) = (world.character.class, world.run.seed);
        // Dead, and past the death screen's pause: Enter leads to the race
        // screen and on to the class screen, which says what waits, and
        // Enter there sets out.
        world.die();
        world.phase = Phase::Dead { t: DEATH_PAUSE };
        ticks(&mut world, &[KeyCode::Enter], 1);
        assert_eq!(world.class_info().carried, 50);
        ticks(&mut world, &[KeyCode::Enter], 1);
        ticks(&mut world, &[KeyCode::Enter], 1);
        assert_eq!(world.phase, Phase::Playing);
        assert!(world.town.is_some(), "the new run starts in town");
        assert_eq!(world.character.currency, 50);
        assert_eq!(world.notice(), Some("50 coin passed on to you"));
        assert_eq!((world.character.level, world.character.xp), (1, 0));
        assert_eq!(world.character.class, class);
        assert_ne!(world.run.seed, seed);
        assert_eq!(world.town.as_ref().unwrap().leads_to, 1);
        // With nothing to pass on, nothing is said.
        world.character.currency = 19;
        world.die();
        world.phase = Phase::Dead { t: DEATH_PAUSE };
        ticks(&mut world, &[KeyCode::Enter], 1);
        assert_eq!(world.class_info().carried, 0);
        ticks(&mut world, &[KeyCode::Enter], 1);
        ticks(&mut world, &[KeyCode::Enter], 1);
        assert!(world.town.is_some() && world.session.menu.is_none());
        assert_eq!(world.character.currency, 0);
        assert_eq!(world.notice(), None);
    }
}
