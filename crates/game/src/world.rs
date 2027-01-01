//! The running game: a run, the floor it has reached, the player on it, and
//! how they are presented.

use dungeon::{Floor, Tile};
use engine::{
    Camera, Color, FrameParams, Gpu, InputState, KeyCode, Lighting, MouseButton, Renderer, Scene,
    Ui,
    glam::{Vec2, Vec3},
};

use crate::{
    actors::{self, ModelSet},
    character_ui::{self, CharacterScreen, SheetInput},
    combat::{self, Combat, Event, ShotKind},
    decor,
    explored::Explored,
    floor_mesh,
    ground::{self, Ground, GroundItem},
    growth::{Deed, XpFeed},
    hud, interact,
    inventory_ui::{self, InventoryScreen, ScreenInput},
    items::{self, Character, Item, ItemId, ItemIds},
    loot,
    map_ui::{self, MapUp},
    particles::Particles,
    player::{EYE_HEIGHT, MoveIntent, Player},
    races::Race,
    relics::{self, Relic},
    rng::Rng,
    run::{FLOORS_PER_LAYER, Run},
    sheet::Sheet,
    shop_ui::ShopScreen,
    textures,
    torches::{self, Torch},
    town::{self, Portal, Role, Town},
    town_art,
    trainer_ui::TrainerScreen,
};

/// Radians of turn per unit of mouse motion.
const MOUSE_SENSITIVITY: f32 = 0.0025;
/// Seconds to fade to black on the stairs, and again to fade back in below.
pub const FADE_TIME: f32 = 0.35;
/// The key that uses whatever the player is standing on or facing.
pub const USE_KEY: KeyCode = KeyCode::KeyE;
/// Seconds the floor's name stays up after arriving on it.
pub const BANNER_TIME: f32 = 3.0;

/// Seconds after dying before a new run can be started, or the fallen can
/// wake.
pub const DEATH_PAUSE: f32 = 1.0;
/// Tells the relic a boss leaves from everything else it does.
const RELIC_SALT: u64 = 0x5EE4_1C0B;
/// How often a layer's boss leaves one.
const RELIC_CHANCE: f32 = 0.5;
/// Keys that attack, besides the left mouse button.
pub const ATTACK_KEYS: [KeyCode; 1] = [KeyCode::KeyF];
/// Keys that guard, besides the right mouse button.
pub const GUARD_KEYS: [KeyCode; 1] = [KeyCode::KeyQ];
/// The key that dodges.
pub const DODGE_KEY: KeyCode = KeyCode::Space;
/// The key that looses the run's trait, if it is one that is loosed (see
/// [`crate::traits::loose`]).
pub const TRAIT_KEY: KeyCode = KeyCode::KeyR;
/// The keys of the active skills, one to a slot (see
/// [`crate::skills::KEY_NAMES`], which is what the screens call them).
pub const SKILL_KEYS: [KeyCode; crate::skills::SLOTS] = [KeyCode::KeyZ, KeyCode::KeyX];
/// Keys that lead on from the death screen: to the next character, or to
/// the town for one death is not the end of.
const RESTART_KEYS: [KeyCode; 3] = [KeyCode::Enter, KeyCode::NumpadEnter, USE_KEY];

/// Seconds the mana bar flashes after a cast fizzles.
const FIZZLE_TIME: f32 = 0.4;
/// Seconds the stamina bar flashes after a dodge or a heavy is refused.
const WINDED_TIME: f32 = 0.4;
/// Seconds a notice stays up, fading out over the last of them.
pub const NOTICE_TIME: f32 = 2.5;
/// Names the coin of a secret room an elixir found, which has no door tile
/// to go by: mixed with how many the elixir has found on this floor.
const ELIXIR_KEY: u64 = 0xE11C_5180_0000_0000;
const NOTICE_FADE: f32 = 0.5;

/// What the game is doing between ticks.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Phase {
    /// Normal play.
    Playing,
    /// Going down the stairs: fading out, the player held still.
    Leaving { t: f32 },
    /// Just arrived on a new floor: fading in.
    Arriving { t: f32 },
    /// The run is over. `t` counts seconds since the killing blow.
    Dead { t: f32 },
    /// Sat down to a rest (spec 4.2a), `t` seconds into it: the dungeon
    /// stands still until the player is up again.
    Resting { t: f32, kind: crate::rest::Kind },
}

/// What pressing the use key did.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Used {
    Nothing,
    /// Picked up the item with this id from the floor.
    Took(ItemId),
    /// Reached for an item on the floor with no room to carry it.
    PackFull,
    /// Opened the chest at this index into [`Combat::chests`].
    OpenedChest(usize),
    /// Turned to the altar at this index into [`Combat::altars`].
    Altar(usize),
    /// Reached for a chest that was none (see [`crate::combat::Ambush`]).
    Sprung,
    /// Started down the stairs.
    Stairs,
    /// Found the secret door at this tile.
    SecretDoor(u32, u32),
    /// Tried the way down while the floor's boss still stands.
    Sealed,
    /// Stepped into a portal: to [Town], or from it back down.
    Portal,
    /// Turned to one of the townsfolk to trade or to train.
    Dealt(Role),
    /// Turned to one of the honest keepers, who will not trade with a
    /// Thief.
    TurnedAway(Role),
    /// Pulled the lever that is worked from this tile.
    PulledLever(u32, u32),
    /// Took the bar off the door on this tile.
    Unbarred(u32, u32),
    /// Tried the shut door on this tile, which does not open from here.
    Held(u32, u32),
    /// Put out the wall torch at this index into [`World::torches`].
    Snuffed(usize),
}

/// Where the player is bound while [`Phase::Leaving`] fades the floor out.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Travel {
    /// Down the stairs, to the next floor.
    #[default]
    Stairs,
    /// Through a slain boss's portal, to [Town].
    ToTown,
    /// Through [Town]'s portal: to the first floor of the next layer, or
    /// on a visit by waystone back to the floor it was made from.
    FromTown,
    /// Through a portal a waystone called up, to [Town] for a visit: the
    /// floor is kept as it stands, to come back to (spec 4.1c).
    Visit,
}

pub struct World {
    pub run: Run,
    pub floor: Floor,
    pub player: Player,
    /// Seconds of simulated time, drives the torch flicker.
    pub time: f32,
    pub phase: Phase,
    /// The floor changed since its mesh was last uploaded.
    mesh_dirty: bool,
    /// Seconds since the player arrived on this floor.
    pub on_floor_for: f32,
    /// Enemies, chests and the player's own fighting state.
    pub combat: Combat,
    /// What happened in combat during the last tick.
    pub events: Vec<Event>,
    /// What the player threw since the last tick of the fight, to be heard
    /// and seen in the next: the pack may have been open.
    pub(crate) thrown: Vec<Event>,
    /// Enemies slain this run.
    pub kills: u32,
    /// Seconds played this run, paused and in menus not counted. Not an
    /// `f32`: after a few days of play a tick would no longer add to one.
    pub played: f64,
    /// The day whose daily dungeon this run is ([`crate::daily`]), if any.
    pub daily: Option<u32>,
    /// Uploaded models, once the GPU is ready.
    models: Option<ModelSet>,
    /// Who the player is: class, attributes, gear.
    pub character: Character,
    /// The inventory screen.
    pub(crate) screen: InventoryScreen,
    /// Whether that screen is up. The dungeon stands still while it is.
    pub inventory_open: bool,
    /// The character screen: their numbers, and where each comes from.
    pub(crate) character_screen: CharacterScreen,
    /// Whether that screen is up, never with the inventory. The dungeon
    /// stands still while it is.
    pub character_open: bool,
    /// Bursts of light where bolts have just landed and skills gone off.
    pub(crate) flashes: Vec<actors::Flash>,
    /// Blood, sparks, dust and the like: for the eye alone, in no save.
    pub particles: Particles,
    /// Seconds left of the mana bar's out-of-mana flash.
    fizzle: f32,
    /// Seconds left of the stamina bar's out-of-stamina flash.
    winded: f32,
    /// The torches on this floor's walls, placed when it was generated.
    pub torches: Vec<Torch>,
    /// Whether the player has put out the light they carry, without
    /// putting it away (see [`World::douse`]).
    pub(crate) doused: bool,
    /// The places on this floor that make a sound of their own: the
    /// torches again, and where water drips.
    pub places: crate::sound::ambience::Places,
    /// The cobwebs, dust, rubble and bones on this floor, baked into its
    /// mesh. (What stands on it and can be smashed is in the fight's
    /// keeping: [`Combat::props`].)
    pub litter: Vec<decor::Litter>,
    /// The run's source of item ids.
    pub ids: ItemIds,
    /// A line telling the player what just happened, and the seconds it has
    /// left.
    notice: Option<(String, f32)>,
    /// Potion effects that last a while, such as the sight elixir.
    pub effects: crate::potions::Effects,
    /// Items lying on this floor.
    pub ground: Ground,
    /// What the player has seen of this floor: all the map may show.
    pub explored: Explored,
    /// Which map is up, besides the minimap.
    pub map_up: MapUp,
    /// The game's sound. Silent until opened; tests never open it.
    pub sfx: crate::sound::Sfx,
    /// The player's settings, and where they are kept. In memory only
    /// unless the game loads the player's own.
    pub prefs: crate::settings::Prefs,
    /// The pause screen. Nothing in the dungeon moves while it is up.
    pub pause: crate::settings_ui::PauseMenu,
    /// Experience just gained and the moment of a new level, for the HUD.
    pub xp_feed: XpFeed,
    /// Coin just gained or spent, for the HUD.
    pub coin_feed: crate::purse::CoinFeed,
    /// The passives that have just done their work, for the HUD.
    pub perk_lights: hud::PerkLights,
    /// [Town], while the player is in it: `floor` is then the town itself
    /// and `run.depth` the last floor they left (or 1 before the first).
    pub town: Option<Town>,
    /// The open portal on this floor, if there is one: [Town]'s own, the
    /// one a layer's boss leaves behind, or one a waystone called up.
    pub portal: Option<Portal>,
    /// The floor a visit to [Town] by waystone was made from, kept as it
    /// was left, while the player is away from it (spec 4.1c).
    pub parked: Option<crate::waystone::Parked>,
    /// Where the fade the player is leaving by leads.
    pub travel: Travel,
    /// Which of the townsfolk the player is dealing with: their screen is
    /// up, and nothing else moves.
    pub dealing: Option<Role>,
    /// Which of [`Combat::altars`] the player is weighing the bargain of:
    /// its card is up, and nothing else moves.
    pub bargain: Option<usize>,
    /// That card.
    pub(crate) altar_card: crate::altar_ui::AltarCard,
    /// The merchant's screen and the trainer's.
    pub shop: ShopScreen,
    /// The jeweller's side of the same screen.
    pub jeweller: ShopScreen,
    /// The black market's.
    pub smuggler: ShopScreen,
    pub trainer: TrainerScreen,
    /// How many secret rooms an elixir has found on this floor: each takes
    /// its coin from a stream of its own.
    pub(crate) deeds: u64,
    /// The gates and barred doors on this floor that are on their way open.
    pub(crate) doors: crate::doors::Doors,
    /// What this floor was like as it was made: what a save measures its
    /// changes from.
    pub(crate) made: crate::save::world::AsMade,
    /// What lasts beyond a run: the saved characters, which of them this
    /// run is kept in, and the screens before a run (see [`crate::menu`]).
    pub session: crate::menu::Session,
    /// What the player's Discord profile is told of the game. Off until the
    /// game opens it; tests and the headless modes never do.
    pub discord: crate::presence::Link,
    /// The rest key held down in play, and for how many seconds: its rest
    /// begins at [`crate::rest::HOLD_TIME`].
    pub(crate) rest_hold: Option<(crate::rest::Kind, f32)>,
    /// What a screen said this tick sounds like, for
    /// [`World::touch_cue`].
    pub(crate) touched: Option<crate::sound::Cue>,
    /// Seconds until the choice moving on a screen may tick again.
    pub(crate) move_wait: f32,
}

/// What a foot at `pos` on `floor` comes down on, in the run with `seed`.
fn ground_at(floor: &Floor, town: bool, seed: u64, pos: Vec2) -> crate::sound::Ground {
    if town {
        return crate::sound::Ground::Cobbles;
    }
    let room = floor.room_index_at(pos.x as u32, pos.y as u32);
    let theme = room.map(|i| decor::themes(floor, seed)[i]);
    crate::sound::Ground::of(&crate::strata::finish(floor.depth, theme))
}

impl World {
    /// Starts on the floor `run` has reached, at its entrance.
    #[cfg(test)]
    pub fn new(run: Run) -> Self {
        Self::with_class(run, items::Class::Barbarian)
    }

    /// As [`World::new`], playing `class`, with no trait.
    pub fn with_class(run: Run, class: items::Class) -> Self {
        Self::with_trait(run, class, None)
    }

    /// As [`World::with_class`], with `run_trait` picked for the run (spec
    /// 4.6). One that is not the class's own is left out.
    pub fn with_trait(
        run: Run,
        class: items::Class,
        run_trait: Option<crate::traits::Trait>,
    ) -> Self {
        Self::with_specialty(run, class, run_trait, None)
    }

    /// As [`World::with_trait`], with `specialty` picked as the kind of
    /// weapon an Apprentice makes their own (spec 4.6): one of
    /// [`crate::traits::specialties`], the first of them if it is not or
    /// none is picked. Nothing to any other class.
    pub fn with_specialty(
        run: Run,
        class: items::Class,
        run_trait: Option<crate::traits::Trait>,
        specialty: Option<items::WeaponKind>,
    ) -> Self {
        let who = crate::classes::Wearer::picked(class, run_trait, specialty);
        let floor = run.generate_floor();
        let made = crate::save::world::AsMade::of(&floor);
        let player = Player::spawn(&floor, floor.entrance);
        let mut ids = ItemIds::new();
        let mut character = loot::starting_character(who, run.seed, &mut ids);
        character.run_trait = run_trait.filter(|t| t.class() == class);
        let mut combat = Combat::new();
        combat.more_elites = crate::traits::more_elites(&character);
        combat.populate(&floor, run.seed);
        // A trait that forbids a weapon sets out bare-handed.
        if crate::traits::weaponless(&character) {
            let hand = items::Place::Equipped(items::Slot::MainHand);
            let _ = character.inventory.take(hand);
        }
        character.health = character.max_health();
        character.mana = character.max_mana();
        let torches = torches::place(&floor, run.seed);
        let furnishing = decor::place(&floor, &torches, run.seed);
        combat.props = furnishing.props;
        combat.altars = furnishing.altars;
        let places = crate::sound::ambience::Places::of(&floor, &torches, run.seed);
        let explored = Explored::for_grid(&floor);
        let mut world = Self {
            run,
            floor,
            player,
            time: 0.0,
            phase: Phase::Playing,
            mesh_dirty: true,
            on_floor_for: 0.0,
            combat,
            events: Vec::new(),
            thrown: Vec::new(),
            kills: 0,
            played: 0.0,
            daily: None,
            models: None,
            character,
            screen: InventoryScreen::new(),
            inventory_open: false,
            character_screen: CharacterScreen::new(),
            character_open: false,
            flashes: Vec::new(),
            particles: Particles::default(),
            fizzle: 0.0,
            winded: 0.0,
            torches,
            doused: false,
            places,
            litter: furnishing.litter,
            ids,
            notice: None,
            effects: crate::potions::Effects::default(),
            ground: Ground::new(),
            explored,
            map_up: MapUp::Off,
            sfx: crate::sound::Sfx::default(),
            prefs: crate::settings::Prefs::default(),
            pause: crate::settings_ui::PauseMenu::default(),
            xp_feed: XpFeed::default(),
            coin_feed: crate::purse::CoinFeed::default(),
            perk_lights: hud::PerkLights::default(),
            town: None,
            portal: None,
            parked: None,
            travel: Travel::default(),
            dealing: None,
            bargain: None,
            altar_card: crate::altar_ui::AltarCard::default(),
            shop: ShopScreen::new(),
            jeweller: ShopScreen::of(crate::shop::Keeper::Jeweller),
            smuggler: ShopScreen::of(crate::shop::Keeper::Smuggler),
            trainer: TrainerScreen::new(),
            deeds: 0,
            doors: crate::doors::Doors::default(),
            made,
            session: crate::menu::Session::default(),
            discord: crate::presence::Link::default(),
            rest_hold: None,
            touched: None,
            move_wait: 0.0,
        };
        world.apply_gear();
        world.combat.fighter.health = world.combat.fighter.max_health;
        world.combat.fighter.mana = world.combat.fighter.max_mana;
        world.combat.fighter.stamina = world.combat.fighter.max_stamina;
        world.look_around();
        world
    }

    /// Tells the player something in a line on the HUD, replacing whatever
    /// was up.
    pub fn notify(&mut self, text: impl Into<String>) {
        self.notice = Some((text.into(), NOTICE_TIME));
    }

    /// The notice on show, if any.
    #[cfg(test)]
    pub fn notice(&self) -> Option<&str> {
        self.notice.as_ref().map(|(text, _)| text.as_str())
    }

    /// Drinks from belt cell `cell` and tells the player how it went: in the
    /// inventory screen's status bar while that is open, else on the HUD.
    ///
    /// A waystone is not drunk but set down, and opens its portal
    /// ([`World::set_waystone`]).
    pub fn drink_belt(&mut self, cell: usize) -> crate::potions::Drink {
        let place = items::Place::Belt(cell);
        let what = match self.character.inventory.get(place).map(|item| item.kind) {
            Some(items::ItemKind::Consumable(what)) => Some(what),
            _ => None,
        };
        use items::Consumable as C;
        let drink = match what {
            Some(C::Waystone) => self.set_waystone(place),
            Some(C::SmokeBomb) => self.throw_smoke(place),
            Some(C::FrostFlask) => self.throw_frost(place),
            Some(C::BlackCandle) => self.light_candle(place),
            Some(C::FloorChart) => self.read_chart(place),
            _ => crate::potions::drink_from(
                place,
                &mut self.character,
                &mut self.combat.fighter,
                &mut self.effects,
            ),
        };
        if let (crate::potions::Drink::Drank(_), Some(what)) = (&drink, what) {
            self.drunk(what);
            // Seen and heard with the next tick of the fight, which may be
            // some way off if a screen is up.
            if crate::potions::braces(what, &self.combat.fighter) {
                self.thrown.push(Event::Proc {
                    enchant: crate::enchants::Enchant::Bracing,
                });
            }
        }
        if let Some(cue) = crate::sound::used_cue(what, &drink) {
            let me = crate::sound::Listener::of(&self.player);
            self.sfx.play(cue, me, false);
        }
        if let Some(text) = drink.message() {
            if self.inventory_open {
                self.screen.tell(text);
            } else {
                self.notify(text);
            }
        }
        drink
    }

    /// Throws the frost flask at `place` at whoever is looked at, or as far
    /// ahead as it goes (see [`crate::frost`]).
    fn throw_frost(&mut self, place: items::Place) -> crate::potions::Drink {
        use crate::potions::Drink;
        if self.combat.fighter.is_dead() {
            return Drink::Refused("You are dead");
        }
        let Ok(flask) = self.character.inventory.take(place) else {
            return Drink::Nothing;
        };
        let (from, forward) = (self.player.pos, self.player.forward());
        let at = crate::frost::lands(&self.combat, &self.floor, from, forward);
        let enemies = &mut self.combat.enemies;
        Drink::Drank(
            match crate::frost::burst(enemies, &self.floor, at, &mut self.thrown) {
                0 => flask.name,
                1 => format!("{}  1 enemy is chilled", flask.name),
                n => format!("{}  {n} enemies are chilled", flask.name),
            },
        )
    }

    /// Lights the black candle at `place`: a Death Mark on whoever is looked
    /// at, as the skill would put there, but for its mana and its wait.
    fn light_candle(&mut self, place: items::Place) -> crate::potions::Drink {
        use crate::potions::Drink;
        if self.combat.fighter.is_dead() {
            return Drink::Refused("You are dead");
        }
        let (from, forward) = (self.player.pos, self.player.forward());
        let range = crate::combat::DEATH_MARK_RANGE;
        match self.combat.aimed_at(&self.floor, from, forward, range) {
            None => return Drink::Refused("There is no one there to mark"),
            Some(i) if self.combat.enemies[i].is_marked() => {
                return Drink::Refused("They are marked already");
            }
            Some(_) => {}
        }
        let Ok(candle) = self.character.inventory.take(place) else {
            return Drink::Nothing;
        };
        self.combat
            .death_mark(&self.floor, from, forward, &mut self.thrown);
        Drink::Drank(format!("{}  they are marked for death", candle.name))
    }

    /// Reads the floor chart at `place`: all that can be walked to from here
    /// is on the map.
    fn read_chart(&mut self, place: items::Place) -> crate::potions::Drink {
        use crate::potions::Drink;
        if self.combat.fighter.is_dead() {
            return Drink::Refused("You are dead");
        }
        if self.town.is_some() {
            return Drink::Refused("You know your way about town");
        }
        if self.explore_everything() == 0 {
            return Drink::Refused("It shows nothing new");
        }
        match self.character.inventory.take(place) {
            Ok(chart) => Drink::Drank(format!("{}  the floor is on your map", chart.name)),
            Err(_) => Drink::Nothing,
        }
    }

    /// Bursts the smoke bomb at `place` where the player stands (see
    /// [`crate::smoke`]).
    fn throw_smoke(&mut self, place: items::Place) -> crate::potions::Drink {
        use crate::potions::Drink;
        if let Some(refused) =
            crate::potions::not_for(items::Consumable::SmokeBomb, &self.character)
        {
            return refused;
        }
        if self.combat.fighter.is_dead() {
            return Drink::Refused("You are dead");
        }
        let Ok(bomb) = self.character.inventory.take(place) else {
            return Drink::Nothing;
        };
        let pos = self.player.pos;
        let fooled = crate::smoke::burst(&mut self.combat.enemies, pos, &mut self.thrown);
        Drink::Drank(match fooled {
            0 => bomb.name,
            1 => format!("{}  1 enemy has lost you", bomb.name),
            n => format!("{}  {n} enemies have lost you", bomb.name),
        })
    }

    /// Potions in play: the belt keys in normal play, then the lasting
    /// effects' tick (not while dead).
    fn tick_potions(&mut self, input: &InputState, dt: f32) {
        if self.phase == Phase::Playing
            && let Some(cell) = crate::potions::belt_key(input)
        {
            self.drink_belt(cell);
        }
        // Nor during a rest: an elixir's time is counted in play.
        if matches!(self.phase, Phase::Dead { .. } | Phase::Resting { .. }) {
            return;
        }
        let mut done = self.effects.tick(&mut self.floor, self.player.pos, dt);
        // Some races see for themselves what is close by.
        let near = self.character.race.def().finds_doors;
        if near > 0.0 {
            let found = crate::potions::reveal_near(&mut self.floor, self.player.pos, near);
            done.revealed.extend(found);
        }
        self.found_secrets(&done.revealed);
        if done.sight_ended {
            self.notify(crate::potions::SIGHT_ENDED);
        }
    }

    /// The secret doors at `doors` have just been shown to the player, by an
    /// elixir or an altar's bell: each room is found as surely as by a hand
    /// on the wall.
    pub(crate) fn found_secrets(&mut self, doors: &[(u32, u32)]) {
        if doors.is_empty() {
            return;
        }
        self.mesh_dirty = true;
        self.combat.ground_changed();
        for &door in doors {
            self.glimmer(door);
            self.award(Deed::FoundSecretRoom, ELIXIR_KEY ^ self.deeds);
            self.deeds += 1;
        }
    }

    /// The light the player carries, if any: the brightest of what is
    /// equipped, a torch in the off hand or a lantern at the belt (see
    /// [`carried_light`]). Without one, or with it put out, the dungeon is
    /// lit by its wall torches and nothing else.
    pub fn light(&self) -> Option<items::LightSource> {
        self.character.inventory.light().filter(|_| !self.doused)
    }

    /// Gives the character a torch or a lantern and equips it, whatever is
    /// in its way going into the pack. For trying one out (`--light`), not
    /// part of play. False if there was no room.
    pub fn give_light(&mut self, source: items::LightSource) -> bool {
        let id = self.ids.next();
        let item = match source {
            items::LightSource::Torch => crate::loot::torch(id),
            items::LightSource::Lantern => crate::loot::lantern(id),
        };
        let inventory = &mut self.character.inventory;
        let Ok(at) = inventory.add(item) else {
            return false;
        };
        let equipped = inventory.equip(at).is_ok();
        self.apply_gear();
        equipped
    }

    /// Gives the character `relic`, made for the floor, and puts it on,
    /// whatever is in its way going into the pack: both hands' for one that
    /// needs them, and a weapon that needs both for a shield. For trying one
    /// out (`--relic`), not part of play. False if there was no room.
    pub fn give_relic(&mut self, relic: Relic) -> bool {
        let who = crate::classes::Wearer::of(&self.character);
        let mut rng = self.loot_rng(RELIC_SALT);
        let item = loot::relic(relic, who, self.run.depth, &mut rng, &mut self.ids);
        let inventory = &mut self.character.inventory;
        let Ok(at) = inventory.add(item) else {
            return false;
        };
        let equipped = inventory.equip(at).is_ok();
        self.apply_gear();
        equipped
    }

    /// Trains every skill of the character's class, one for each key, and
    /// puts them on their keys ready, the character raised to the level the
    /// last of them asks for if short of it and made whole again. Nothing is
    /// paid. For trying the skills out and picturing them (`--skills`), not
    /// part of play.
    pub fn give_skills(&mut self) {
        let ch = &mut self.character;
        let defs = crate::training::catalogue(ch.class);
        let needed = defs
            .iter()
            .filter(|d| d.skill.is_some())
            .map(|d| d.level)
            .max()
            .unwrap_or(1);
        ch.level = ch.level.max(needed);
        crate::training::refresh(ch);
        for (perk, def) in ch.perks.iter_mut().zip(defs) {
            if def.skill.is_some() {
                perk.state = items::PerkState::Trained;
            }
        }
        self.apply_gear();
        let (ch, fighter) = (&mut self.character, &mut self.combat.fighter);
        ch.health = ch.max_health();
        ch.mana = ch.max_mana();
        fighter.health = fighter.max_health;
        fighter.mana = fighter.max_mana;
        fighter.stamina = fighter.max_stamina;
    }

    /// Trains everything the character's class can learn, as
    /// [`World::give_skills`] does the skills, at the level the last of it
    /// asks for: of each pick the first, or with `side` 1 the second
    /// (`--perks`).
    pub fn give_perks(&mut self, side: usize) {
        let ch = &mut self.character;
        let class = ch.class;
        let levels = crate::training::PICK_LEVELS;
        ch.level = levels.into_iter().fold(ch.level, u32::max);
        crate::training::refresh(ch);
        for (i, perk) in ch.perks.iter_mut().enumerate() {
            let rival = crate::training::rival(class, i);
            if rival.is_none_or(|r| (r < i) == (side == 1)) {
                perk.state = items::PerkState::Trained;
            }
        }
        crate::training::refresh(ch);
        self.give_skills();
    }

    /// The form of the weapon in the player's main hand, if any: what is
    /// seen there.
    pub fn held_form(&self) -> Option<crate::forms::Form> {
        self.character
            .inventory
            .equipped(items::Slot::MainHand)
            .and_then(crate::forms::Form::of_item)
    }

    /// The weapon in the player's main hand as it is seen there, if any:
    /// its form, and the rarity it is made as.
    pub fn held_arm(&self) -> Option<(crate::forms::Form, items::Rarity)> {
        let item = self.character.inventory.equipped(items::Slot::MainHand)?;
        Some((crate::forms::Form::of_item(item)?, item.rarity))
    }

    /// What is magic about the weapon in the player's main hand, as it is
    /// seen there: nothing, for a plain one or a bare hand.
    pub fn held_charm(&self) -> actors::Charm {
        self.character
            .inventory
            .equipped(items::Slot::MainHand)
            .map_or(actors::Charm::NONE, actors::Charm::of)
    }

    /// The kind of weapon in the player's main hand, if any.
    pub fn held(&self) -> Option<items::WeaponKind> {
        match self
            .character
            .inventory
            .equipped(items::Slot::MainHand)
            .map(|item| item.kind)
        {
            Some(items::ItemKind::Weapon { kind, .. }) => Some(kind),
            _ => None,
        }
    }

    /// Brings the player's fighting numbers in line with their character and
    /// what they have equipped: maximum health, mana and stamina and how
    /// fast health and stamina come back from attributes, and the weapon
    /// (how it attacks from its kind, its damage from the middle of the
    /// item's range, until hits roll) from the main hand, its damage
    /// and timing scaled by the attributes (see [`crate::derived`]), and
    /// what a raised guard holds back from the main hand and a shield.
    pub fn apply_gear(&mut self) {
        let held = self.held();
        // Trained perks, the class's passive and the run's trait (spec 4.6)
        // add to some of the same numbers.
        let boons = crate::traits::boons(&self.character);
        let fighter = &mut self.combat.fighter;
        fighter.race = self.character.race;
        fighter.max_health = self.character.max_health().max(1) as f32;
        fighter.health = fighter.health.min(fighter.max_health);
        fighter.max_mana = self.character.max_mana() as f32;
        fighter.mana = fighter.mana.min(fighter.max_mana);
        fighter.max_stamina = crate::derived::max_stamina(&self.character);
        fighter.stamina = fighter.stamina.min(fighter.max_stamina);
        fighter.stamina_regen = crate::derived::stamina_regen(&self.character);
        fighter.health_regen = crate::derived::health_regen(&self.character);
        fighter.mana_regen = boons.mana_regen;
        fighter.weapon = crate::derived::weapon(&self.character);
        fighter.block_share = crate::derived::block_share(&self.character);
        fighter.armour = self.character.inventory.armour() as f32;
        fighter.healing = boons.healing;
        fighter.harm = boons.harm;
        fighter.life_steal = crate::traits::life_steal(&self.character);
        fighter.big_game = crate::traits::big_game(&self.character);
        fighter.stealth = crate::derived::stealth(&self.character);
        fighter.raises = crate::traits::raising(&self.character);
        fighter.companions = boons.companions;
        // A coat of oil goes with the weapon it was on.
        fighter.venom = crate::poison::venom(&self.character);
        if fighter.venom <= 0.0 {
            fighter.coated = 0;
        }
        let hand = self.character.inventory.equipped(items::Slot::MainHand);
        let hand = hand.map(|item| item.id);
        if fighter.hand != hand {
            (fighter.hand, fighter.oiled) = (hand, 0);
        }
        fighter.flow = crate::mastery::flow(&self.character);
        // What some skills ask of the weapon in hand: that it is a
        // one-handed blade, or the kind the character has made their own.
        fighter.blade = held.is_some_and(|kind| kind.def().blade);
        fighter.own = held.is_some() && held == self.character.specialty;
        // The skills on the keys are the ones trained, and Wisdom sets how
        // long each is waited for.
        fighter.learn(crate::training::skills(&self.character));
        fighter.cooldown_scale = crate::derived::cooldown(&self.character);
        // What the worn enchants do in the fight (spec 4.5). A count or a
        // window whose enchant has come off goes with it.
        fighter.gear = crate::enchants::Gear::of(&self.character);
        // And what the trained passives do (spec 4.6).
        fighter.take_rules(crate::training::rules(&self.character));
        (fighter.knack.bleed, fighter.knack.toxin) = crate::poison::dose(&self.character);
        if fighter.gear.flurry <= 0.0 {
            fighter.flurry = 0;
            fighter.flurry_left = 0.0;
        }
        if fighter.gear.riposte <= 0.0 {
            fighter.riposte = 0.0;
        }
    }

    /// Makes the character, just set out, one of `race` called `name`, or
    /// by the name drawn for them if it is empty; whole, with all their race
    /// gives and takes counted in.
    pub fn be(&mut self, name: &str, race: Race) {
        if !name.is_empty() {
            self.character.name = name.to_string();
        }
        self.character.race = race;
        self.player.eyes = race.def().eyes;
        self.character.health = self.character.max_health();
        self.character.mana = self.character.max_mana();
        self.apply_gear();
        let fighter = &mut self.combat.fighter;
        fighter.health = fighter.max_health;
        fighter.mana = fighter.max_mana;
        fighter.stamina = fighter.max_stamina;
    }

    /// Puts the inventory up, in place of the character screen or the full
    /// map if either is. The side map waits under it.
    fn open_inventory(&mut self) {
        self.inventory_open = true;
        self.screen.opened();
        self.character_open = false;
        self.close_full_map();
        self.player.prev_pos = self.player.pos;
    }

    /// Puts the character screen up, in place of the inventory or the full
    /// map if either is. An item picked up in the inventory never left its
    /// cell, and is let go there.
    fn open_character(&mut self) {
        self.character_open = true;
        self.character_screen.opened();
        self.inventory_open = false;
        self.close_full_map();
        self.hold_still();
        self.bring_vitals_in_line();
    }

    /// Has the character's health and mana say what the fighter's do, for a
    /// screen that shows them.
    fn bring_vitals_in_line(&mut self) {
        self.character.health = self.combat.fighter.health.ceil().max(0.0) as u32;
        self.character.mana = self.combat.fighter.mana.max(0.0) as u32;
    }

    /// The numbers of the character as they stand, for the character screen.
    fn sheet(&self) -> Sheet {
        Sheet::of(&self.character, self.facing_depth())
    }

    /// One tick of the character screen. The dungeon is paused meanwhile.
    fn tick_character(&mut self, input: &InputState) {
        self.hold_still();
        self.bring_vitals_in_line();
        let sheet = self.sheet();
        let outcome =
            self.character_screen
                .update(&self.character, &sheet, &SheetInput::from_input(input));
        if outcome.inventory {
            self.open_inventory();
        } else if outcome.close {
            self.character_open = false;
        }
    }

    /// One tick of the inventory screen. The dungeon is paused meanwhile.
    fn tick_inventory(&mut self, input: &InputState, dt: f32) {
        self.hold_still();
        self.bring_vitals_in_line();
        let outcome = self
            .screen
            .update(&mut self.character, &ScreenInput::from_input(input), dt);
        if let Some(cell) = outcome.drink {
            self.drink_belt(cell);
        }
        self.touched = outcome.heard;
        self.drop_at_feet(outcome.dropped);
        if outcome.close {
            self.inventory_open = false;
        }
        if let Some(page) = outcome.turn {
            self.character_screen.turn_to(page);
            self.open_character();
        }
        // Gear may have changed either way.
        self.apply_gear();
    }

    /// Uploads textures and the floor mesh.
    pub fn upload(&mut self, gpu: &Gpu, renderer: &mut Renderer) {
        renderer.set_texture_layers(gpu, &textures::all_with_pictures());
        renderer.set_sheen_layers(textures::layer::ONCE..textures::layer::COUNT);
        self.models = Some(ModelSet::upload(gpu, renderer));
        self.upload_floor(gpu, renderer);
    }

    /// Gives the world models that draw nothing, so that a test without a
    /// GPU can have [`World::draw_scene`] pose and place everything.
    #[cfg(test)]
    pub fn draw_without_gpu(&mut self) {
        self.models = Some(ModelSet::empty());
    }

    fn upload_floor(&mut self, gpu: &Gpu, renderer: &mut Renderer) {
        renderer.clear_meshes();
        let (mesh, rock) = if self.town.is_some() {
            // The town is built its own way: no ceiling, house fronts.
            (crate::town_mesh::build(&dungeon::town()), None)
        } else {
            let soot: Vec<_> = self.torches.iter().map(|t| (t.tile, t.wall)).collect();
            let themes = decor::themes(&self.floor, self.run.seed);
            let depth = self.floor.depth;
            let finish = |x: i32, y: i32| {
                let room = self.floor.room_index_at(x as u32, y as u32);
                crate::strata::finish(depth, room.map(|i| themes[i]))
            };
            let mut mesh = floor_mesh::build_finished(&self.floor, &soot, finish);
            // What has gathered on rock is bent with it, or a web would
            // hang off nothing.
            let first = mesh.vertices.len();
            decor::bake(&mut mesh, &self.litter);
            let rock = crate::rock::Rock::new(&self.floor, &soot, finish);
            rock.bend_mesh(&mut mesh, first);
            (mesh, Some(rock))
        };
        self.particles.bend(rock);
        renderer.add_static_mesh(gpu, &mesh);
        self.mesh_dirty = false;
    }

    /// Puts enemies before the player, for a picture (`--meet`): each of
    /// the kinds `names` lists, with commas between and `-elite` after one
    /// that is to be an elite, four tiles off the way the player faces and
    /// side by side, awake and after them with nothing held back.
    pub fn meet(&mut self, names: &str) -> anyhow::Result<()> {
        use anyhow::Context;
        /// How far off they are put, and how far apart, in tiles.
        const OFF: f32 = 4.0;
        const APART: f32 = 0.9;
        let mut wanted = Vec::new();
        for name in names.split(',').map(str::trim) {
            let (name, elite) = match name.strip_suffix("-elite") {
                Some(plain) => (plain, true),
                None => (name, false),
            };
            let spoken = name.replace(['-', '_'], " ");
            let kind = combat::EnemyKind::ALL
                .into_iter()
                .find(|kind| kind.def().name.eq_ignore_ascii_case(&spoken))
                .with_context(|| format!("--meet: {name:?} is not a kind of enemy"))?;
            wanted.push((kind, elite));
        }
        let ahead = self.player.forward();
        let across = Vec2::new(-ahead.y, ahead.x);
        let middle = (wanted.len() as f32 - 1.0) / 2.0;
        for (i, (kind, elite)) in wanted.into_iter().enumerate() {
            let pos = self.player.pos + ahead * OFF + across * (i as f32 - middle) * APART;
            let mut enemy = combat::Enemy::new(kind, elite, self.floor.depth, pos);
            // Each its own, so that a nest does not move as one.
            enemy.loot_seed = 0x3E37 + 331 * i as u64;
            enemy.face(-ahead);
            enemy.mind = combat::Mind::Chasing;
            self.combat.enemies.push(enemy);
        }
        Ok(())
    }

    /// Re-uploads the floor mesh if the floor changed since the last upload.
    pub fn sync_floor(&mut self, gpu: &Gpu, renderer: &mut Renderer) {
        if self.mesh_dirty {
            self.upload_floor(gpu, renderer);
        }
    }

    /// The floor under the player is not the one whose mesh was last
    /// uploaded: it is uploaded afresh at the next frame.
    pub(crate) fn floor_changed(&mut self) {
        self.mesh_dirty = true;
    }

    /// Whether the floor mesh on the GPU is out of date.
    #[cfg(test)]
    pub fn mesh_dirty(&self) -> bool {
        self.mesh_dirty
    }

    /// Pretends the floor mesh was just uploaded, so tests outside this
    /// module can watch it go stale.
    #[cfg(test)]
    pub fn mesh_uploaded_for_test(&mut self) {
        self.mesh_dirty = false;
    }

    /// The tile under the player's feet.
    pub fn tile_underfoot(&self) -> Tile {
        let p = self.player.pos;
        self.floor.tile(p.x.floor() as i32, p.y.floor() as i32)
    }

    pub fn on_stairs(&self) -> bool {
        self.tile_underfoot() == Tile::StairsDown
    }

    /// Whether the use key does anything: not in the dark between floors, and
    /// not under the full map, which hides what it would be used on.
    fn can_use(&self) -> bool {
        self.phase == Phase::Playing && self.map_up != MapUp::Full
    }

    /// The use key, first that applies: take the item on the floor in reach,
    /// open the chest in reach, turn to the altar in reach, step into the
    /// portal in reach, deal with whoever of the townsfolk is in reach, take
    /// the stairs if standing on them, pull the lever or take the bar off the
    /// door in reach, put out the torch on the wall the player is facing, or
    /// search that wall for a secret door.
    pub fn use_key(&mut self) -> Used {
        if !self.can_use() {
            return Used::Nothing;
        }
        if let Some(used) = self.use_on_loot() {
            return used;
        }
        // One that is spent leaves the key to whatever else is here.
        if let Some(i) = self.altar_in_reach()
            && !self.combat.altars[i].spent
        {
            self.approach_altar(i);
            return Used::Altar(i);
        }
        if let Some(used) = self.use_in_town() {
            return used;
        }
        if self.on_stairs() {
            if self.combat.boss_alive() {
                return Used::Sealed;
            }
            self.travel = Travel::Stairs;
            self.phase = Phase::Leaving { t: 0.0 };
            return Used::Stairs;
        }
        if let Some(used) = self.use_door() {
            return used;
        }
        if let Some(i) = self.torch_in_reach() {
            self.snuff(i);
            return Used::Snuffed(i);
        }
        let facing = interact::facing_tile(
            &self.floor,
            self.player.pos,
            self.player.forward(),
            interact::REACH,
        );
        if let Some((x, y)) = facing
            && self.floor.tile(x, y) == Tile::SecretDoor
            && self.floor.reveal_secret_door(x as u32, y as u32)
        {
            self.mesh_dirty = true;
            // Whatever was sealed in has a way out now.
            self.combat.ground_changed();
            let key = crate::purse::door_key((x as u32, y as u32));
            self.award(Deed::FoundSecretRoom, key);
            return Used::SecretDoor(x as u32, y as u32);
        }
        Used::Nothing
    }

    /// Replaces the floor with the next one down and puts the player at its
    /// entrance.
    fn descend(&mut self) {
        self.run.descend();
        self.set_floor(self.run.generate_floor());
    }

    /// Puts the player on `floor`, at its entrance, with everything that
    /// goes with it: its torches, what sounds on it, its enemies and
    /// chests, and for a floor of the dungeon its furnishings. Whatever lay
    /// about on the last floor is gone, and so are its portal and [Town].
    /// (A floor kept for a visit by waystone is not put back this way: see
    /// [`World::come_back`].)
    pub(crate) fn set_floor(&mut self, floor: Floor) {
        let in_town = floor.kind == dungeon::FloorKind::Town;
        self.made = crate::save::world::AsMade::of(&floor);
        self.floor = floor;
        self.town = None;
        self.portal = None;
        self.dealing = None;
        self.bargain = None;
        self.deeds = 0;
        self.doors = crate::doors::Doors::default();
        // The town is the same on every run, torches and all.
        let seed = if in_town { 0 } else { self.run.seed };
        self.torches = torches::place(&self.floor, seed);
        self.places = crate::sound::ambience::Places::of(&self.floor, &self.torches, seed);
        let pitch = self.player.pitch;
        let entrance = Player::spawn(&self.floor, self.floor.entrance);
        self.player = self.player.moved_to(entrance.pos, entrance.yaw);
        self.player.pitch = pitch;
        self.mesh_dirty = true;
        self.on_floor_for = 0.0;
        self.combat.more_elites = crate::traits::more_elites(&self.character);
        // Whole again on the next floor. A visit to town is none.
        self.combat.fighter.grave_spent &= in_town;
        self.combat.populate(&self.floor, seed);
        // Nobody keeps the dungeon; somebody keeps the town.
        let furnishing = if in_town {
            decor::Decor::default()
        } else {
            decor::place(&self.floor, &self.torches, seed)
        };
        self.combat.props = furnishing.props;
        self.combat.altars = furnishing.altars;
        self.litter = furnishing.litter;
        self.ground.clear();
        self.particles.clear();
        self.flashes.clear();
        self.explored = Explored::for_grid(&self.floor);
        self.look_around();
    }

    /// Maps what the player can see from where they stand. Returns how many
    /// tiles were news.
    pub fn look_around(&mut self) -> usize {
        self.explored
            .reveal_from(&self.floor, self.player.pos, crate::explored::SIGHT_RADIUS)
    }

    /// Maps the floor as if the player had walked everywhere they can get to
    /// from where they stand. Secret rooms stay off it until their doors are
    /// found. Returns how many tiles were news.
    pub fn explore_everything(&mut self) -> usize {
        let p = self.player.pos;
        self.explored.reveal_reachable(
            &self.floor,
            (p.x.floor() as i32, p.y.floor() as i32),
            crate::explored::SIGHT_RADIUS,
        )
    }

    /// How bright the scene is, 0 (black) to 1, for the stairs fade.
    pub fn brightness(&self) -> f32 {
        match self.phase {
            Phase::Playing => 1.0,
            Phase::Leaving { t } => 1.0 - (t / FADE_TIME).clamp(0.0, 1.0),
            Phase::Arriving { t } => (t / FADE_TIME).clamp(0.0, 1.0),
            // The light fails as the player falls.
            Phase::Dead { t } => 1.0 - 0.8 * (t / DEATH_PAUSE).clamp(0.0, 1.0),
            // The eyes close on a rest and open again.
            Phase::Resting { t, kind } => crate::rest::brightness(kind, t),
        }
    }

    /// The player's own movement, then everything that fights.
    fn fight(&mut self, input: &InputState, dt: f32) {
        self.fizzle = (self.fizzle - dt).max(0.0);
        self.winded = (self.winded - dt).max(0.0);
        self.perk_lights.tick(dt);
        for flash in &mut self.flashes {
            flash.age += dt;
        }
        self.flashes.retain(actors::Flash::alive);
        // The fight slows the player and decides whether they may sprint.
        let fighter = &self.combat.fighter;
        let intent = read_intent(input);
        let moving = intent.forward != 0.0 || intent.strafe != 0.0;
        let sprint = intent.run && moving && fighter.can_sprint();
        let intent = MoveIntent {
            run: sprint,
            ..intent
        };
        // Agility quickens (or slows) whatever pace the fight allows.
        let agility = crate::derived::movement(&self.character);
        self.player
            .step_scaled(&self.floor, intent, fighter.move_scale() * agility, dt);
        let controls = read_controls(input, self.player.wish(intent), sprint);
        // A deckhand comes along everywhere but [Town], where there is
        // nothing to fight.
        let mate = crate::traits::has_deckhand(&self.character) && self.town.is_none();
        self.combat.fighter.captain = mate.then_some(self.run.depth.max(1));
        self.combat.fighter.toll = crate::purse::toll(&self.character);
        // A guard that these hands will not raise is refused as a skill is.
        let hollow = combat::rules::Twist::Relic(crate::relics::Relic::HollowHands);
        let guard = input.mouse_pressed(MouseButton::Right)
            || GUARD_KEYS.iter().any(|&k| input.was_pressed(k));
        if guard && self.combat.fighter.has(hollow) {
            self.notify(crate::sheet::NO_GUARD);
            let me = crate::sound::Listener::of(&self.player);
            if let Some(cue) = crate::sound::skill_refused_cue(crate::skills::Refusal::Weapon) {
                self.sfx.play(cue, me, false);
            }
        }
        let before = self.player.pos;
        let forward = self.player.forward();
        // A light put on after the last was taken off burns.
        self.doused &= self.character.inventory.light().is_some();
        self.combat.fighter.lit = self.lit();
        self.combat.flames = self.flames();
        self.events.append(&mut self.thrown);
        self.combat.tick(
            &self.floor,
            &mut self.player.pos,
            forward,
            controls,
            dt,
            &mut self.events,
        );
        // Put down somewhere else (a Blink): don't smear the way between.
        // Anything less is smeared like walking: a prop that takes back
        // this tick's step must leave the view still, not a step behind.
        let dashed = self.combat.fighter.dashed;
        let own = (before - self.player.prev_pos + dashed).length();
        let shoved = self.player.pos - before - dashed;
        if shoved.length() > crate::player::RADIUS {
            self.player.prev_pos += shoved;
        }
        // A Shadowstep leaves them facing the back it put them behind.
        if let Some(to) = self.combat.fighter.turned.take() {
            self.player.yaw = to.x.atan2(-to.y).rem_euclid(std::f32::consts::TAU);
        }
        let mut boss_fell = None;
        let mut died = false;
        let mut refused = None;
        let mut hurt = false;
        for event in &self.events {
            match event {
                Event::PlayerHit { damage } => hurt |= *damage > 0.0,
                Event::EnemyDied { kind, pos, .. } => {
                    self.kills += 1;
                    if kind.is_boss() {
                        boss_fell = Some(*pos);
                    }
                }
                Event::PlayerDied => died = true,
                Event::ShotHit {
                    kind: ShotKind::Bolt,
                    pos,
                }
                | Event::ShotSpent {
                    kind: ShotKind::Bolt,
                    pos,
                } => self
                    .flashes
                    .push(actors::Flash::new(actors::FlashKind::Bolt, *pos)),
                // A nova bursts round where the mage stands; a blink flashes
                // where they left and where they now are.
                Event::SkillLanded {
                    skill: crate::skills::Skill::Nova,
                    pos,
                } => self
                    .flashes
                    .push(actors::Flash::new(actors::FlashKind::Nova, *pos)),
                Event::SkillLanded {
                    skill: crate::skills::Skill::Blink,
                    pos,
                } => {
                    for at in [*pos, self.player.pos] {
                        self.flashes
                            .push(actors::Flash::new(actors::FlashKind::Blink, at));
                    }
                }
                // A slain bloat bursting where it stood.
                Event::EnemyBurst { kind, pos } => self
                    .flashes
                    .push(actors::Flash::new(actors::FlashKind::Burst(*kind), *pos)),
                // One of the raised bursting where it stood, a Death Mark
                // settling, an enemy slammed into something, and poison
                // taken all at once.
                Event::AllyBurst { pos, .. } => self
                    .flashes
                    .push(actors::Flash::new(actors::FlashKind::Unbound, *pos)),
                Event::Marked { pos, .. } => self
                    .flashes
                    .push(actors::Flash::new(actors::FlashKind::Mark, *pos)),
                Event::Slammed { pos, .. } => self
                    .flashes
                    .push(actors::Flash::new(actors::FlashKind::Slammed, *pos)),
                // The cold goes as far as a nova does, and is as pale.
                Event::FrostBurst { pos } => self
                    .flashes
                    .push(actors::Flash::new(actors::FlashKind::Nova, *pos)),
                Event::Blast { pos, radius } => self
                    .flashes
                    .push(actors::Flash::new(actors::FlashKind::Blast(*radius), *pos)),
                Event::PoisonSpent { pos, .. } => self
                    .flashes
                    .push(actors::Flash::new(actors::FlashKind::Venom, *pos)),
                // An enemy that blinks goes in a dull light and comes out in
                // a bright one.
                Event::EnemyBlinked { from, to, .. } => {
                    for (kind, at) in [
                        (actors::FlashKind::Vanished, *from),
                        (actors::FlashKind::Appeared, *to),
                    ] {
                        self.flashes.push(actors::Flash::new(kind, at));
                    }
                }
                Event::EnemyFeatDone {
                    kind,
                    feat: combat::Feat::Slam | combat::Feat::Erupt,
                    pos,
                } => self
                    .flashes
                    .push(actors::Flash::new(actors::FlashKind::Slam(*kind), *pos)),
                Event::EnemyFeatDone {
                    kind,
                    feat: combat::Feat::Keen,
                    pos,
                } => {
                    if let Some(keen) = kind.keen() {
                        let ring = actors::FlashKind::Keen(keen.radius);
                        self.flashes.push(actors::Flash::new(ring, *pos));
                    }
                }
                Event::OutOfMana => self.fizzle = FIZZLE_TIME,
                Event::OutOfStamina => self.winded = WINDED_TIME,
                Event::Perk { sigil, .. } => self.perk_lights.light(*sigil),
                Event::SkillRefused { skill, why } => refused = Some((*skill, *why)),
                _ => {}
            }
        }
        // A skill that would not start says why.
        if let Some((skill, why)) = refused {
            self.notify(why.message(skill));
        }
        if hurt {
            self.spill();
        }
        if let Some(fell) = boss_fell {
            self.open_portal(fell);
        }
        if died {
            self.die();
        } else {
            self.tick_trait(input, dt);
        }
        let (hand, me) = (
            crate::sound::Hand::of(self.held()),
            crate::sound::Listener::of(&self.player),
        );
        // Hauled or shoved along, their feet do no more than their own part.
        let walked = self.player.pos.distance(self.player.prev_pos).min(own);
        let floor = &self.floor;
        self.sfx
            .charging(self.combat.fighter.charge().is_some(), me);
        let (town, seed) = (self.town.is_some(), self.run.seed);
        let inventory = &self.character.inventory;
        let ground = || ground_at(floor, town, seed, me.pos);
        let body = crate::sound::Body {
            walked,
            ground: &ground,
            worn: &|| {
                let chest = inventory.equipped(items::Slot::Chest)?;
                crate::gear::Base::of_item(chest)?.def().make
            },
            health: self.combat.fighter.health / self.combat.fighter.max_health,
            race: self.character.race,
        };
        self.sfx.hear(&self.events, hand, me, &body, dt, |p| {
            !combat::line_of_sight(floor, me.pos, p)
        });
        let burning = self.combat.altars.iter().filter(|a| !a.spent);
        let fires: Vec<Vec2> = (self.combat.blazes.iter().map(|b| b.pos))
            .chain(burning.map(|a| a.pos))
            .collect();
        let around = crate::sound::ambience::Around {
            listener: me,
            depth: self.run.depth,
            places: &self.places,
            enemies: &self.combat.enemies,
            town: self.town.is_some(),
            portals: self
                .portal
                .as_ref()
                .map_or(&[], |p| std::slice::from_ref(&p.pos)),
            fires: &fires,
        };
        self.sfx
            .ambience(&around, dt, |p| !combat::line_of_sight(floor, me.pos, p));
        self.drop_enemy_loot();
        self.award_kills();
    }

    /// Where the score has the player.
    fn score_place(&self) -> crate::sound::score::Place {
        use crate::sound::score::Place;
        if self.session.menu.is_some() {
            Place::Title
        } else if self.town.is_some() {
            Place::Town
        } else {
            Place::Dungeon
        }
    }

    /// One tick of the score. It goes on under the screens, over the dead
    /// and before a run, where nothing else of the sound is ticked.
    fn tick_score(&mut self, dt: f32) {
        let fighter = &self.combat.fighter;
        let scene = crate::sound::score::Scene {
            place: self.score_place(),
            depth: self.run.depth,
            pos: self.player.pos,
            enemies: &self.combat.enemies,
            health: fighter.health / fighter.max_health,
        };
        self.sfx.score(&scene, dt);
    }

    /// The run's trait in play (spec 4.6): its clocks run on, it is told of
    /// every enemy slain this tick, and its key looses it. Whatever that
    /// does to the character's numbers reaches the fight at once.
    fn tick_trait(&mut self, input: &InputState, dt: f32) {
        if self.character.run_trait.is_none() {
            return;
        }
        let mut changed = crate::traits::tick(&mut self.character, dt);
        let mut health = 0.0;
        let mut surged = false;
        for (i, event) in self.events.iter().enumerate() {
            if let Event::EnemyDied {
                kind,
                elite,
                loot_seed,
                ..
            } = *event
            {
                let kill = crate::traits::Kill {
                    kind,
                    elite,
                    magic: slain_by_magic(&self.events, i),
                    counts: kind.kill_counts(elite, loot_seed),
                };
                let gain = crate::traits::on_kill(&mut self.character, kill);
                changed |= gain.changed;
                health += gain.health;
                surged |= gain.surged;
            }
        }
        let me = crate::sound::Listener::of(&self.player);
        if surged && let Some(cue) = crate::sound::surge_cue() {
            self.sfx.play(cue, me, false);
            self.surge();
        }
        if self.phase == Phase::Playing && input.was_pressed(TRAIT_KEY) {
            let loosed = crate::traits::loose(&mut self.character);
            changed |= loosed == crate::traits::Loosed::Frenzy;
            if let Some(text) = loosed.message() {
                self.notify(text);
            }
            if let Some(cue) = crate::sound::loose_cue(loosed) {
                self.sfx.play(cue, me, false);
            }
        }
        if crate::flintlock::carries(&self.character) {
            self.tick_flintlock(input, dt);
        }
        if changed {
            self.apply_gear();
            let fighter = &mut self.combat.fighter;
            fighter.health = (fighter.health + health).min(fighter.max_health);
        }
    }

    /// Takes over from `old` what belongs to the game and not to a run:
    /// what is on the GPU, the sound, the settings, whether a light is
    /// carried, the clock, what lasts between runs, and the link to Discord.
    /// The floor's mesh is uploaded afresh at the next frame.
    pub(crate) fn take_fittings(&mut self, old: &mut World) {
        self.models = old.models.take();
        self.sfx = std::mem::take(&mut old.sfx);
        self.prefs = std::mem::take(&mut old.prefs);
        self.session = std::mem::take(&mut old.session);
        self.discord = std::mem::take(&mut old.discord);
        self.time = old.time;
        self.mesh_dirty = true;
    }

    /// The character has died. With permadeath the run is over: their save
    /// goes with them, and a share of their coin is passed on
    /// ([`World::mourn`]). Without it they have only fallen, and will wake
    /// in [Town] ([`World::fall`]).
    pub(crate) fn die(&mut self) {
        self.phase = Phase::Dead { t: 0.0 };
        if self.character.permadeath {
            self.mourn();
        } else {
            self.fall();
        }
    }

    /// The character dies and the next run starts at once as the same
    /// class: what the death screen and then the class screen lead to.
    #[cfg(test)]
    pub(crate) fn restart(&mut self) {
        self.die();
        self.begin(self.character.class);
    }

    /// One simulation tick.
    pub fn tick(&mut self, input: &InputState, dt: f32) {
        let before = self.touch();
        self.tick_all(input, dt);
        if let Some(cue) = self.touch_cue(&before, input, dt) {
            self.sfx.play_close(cue);
        }
    }

    /// The whole of [`World::tick`] but the sound of hands on the screens.
    pub(crate) fn tick_all(&mut self, input: &InputState, dt: f32) {
        // Until this tick is known to be one the dungeon moves in.
        self.particles.hold();
        // A screen before a run has the tick to itself, and all the keys.
        if self.session.menu.is_some() {
            self.tick_score(dt);
            self.tick_menu(input, dt);
            return;
        }
        // The pause screen, while up, has the tick to itself. Escape puts it
        // up, unless it is closing the inventory, the character screen or
        // the map.
        if self.pause.open {
            self.tick_pause(input, dt);
            if std::mem::take(&mut self.pause.leave) {
                // Main menu: the run is saved and put away.
                self.pause.hide();
                self.open_characters();
            }
            return;
        }
        if input.was_pressed(KeyCode::Escape)
            && !self.inventory_open
            && !self.character_open
            && !self.map_showing()
            && self.dealing.is_none()
            && self.bargain.is_none()
        {
            self.open_pause();
            return;
        }
        let masked = self.pause.mask_click(input);
        let input = masked.as_ref().unwrap_or(input);
        self.time += dt;
        self.tick_score(dt);
        self.events.clear();
        if self.phase == Phase::Playing {
            if self.dealing.is_some() {
                self.tick_dealing(input, dt);
                return;
            }
            if self.bargain.is_some() {
                self.tick_bargain(input, dt);
                return;
            }
            // A screen opened this tick does not see the tick: the same key
            // press must not close it again.
            let character_key = input.was_pressed(character_ui::TOGGLE_KEY);
            // The map's key, on any of the character's pages, is for the map.
            if (self.inventory_open || self.character_open) && input.was_pressed(map_ui::MAP_KEY) {
                self.open_full_map();
                return;
            }
            if self.inventory_open {
                if character_key {
                    self.open_character();
                } else {
                    self.tick_inventory(input, dt);
                }
                return;
            }
            if self.character_open {
                self.tick_character(input);
                return;
            }
            if input.was_pressed(inventory_ui::TOGGLE_KEY) {
                self.open_inventory();
                return;
            }
            if character_key {
                self.open_character();
                return;
            }
        }
        self.toggle_map(input);
        self.tick_autosave(dt);
        self.on_floor_for += dt;
        self.xp_feed.tick(dt);
        self.coin_feed.tick(dt);
        if let Some(portal) = &mut self.portal
            && !portal.tick(dt)
        {
            self.portal_gone();
        }
        if let Some((_, left)) = &mut self.notice {
            *left -= dt;
            if *left <= 0.0 {
                self.notice = None;
            }
        }
        self.tick_potions(input, dt);
        self.tick_rest_clock(dt);
        let mut used = Used::Nothing;
        match self.phase {
            Phase::Playing => {
                self.fight(input, dt);
                if self.phase == Phase::Playing && input.was_pressed(USE_KEY) {
                    used = self.use_key();
                    if let Some(cue) = crate::sound::use_cue(used, &self.combat.chests) {
                        let me = crate::sound::Listener::of(&self.player);
                        self.sfx.play(cue, me, false);
                    }
                }
                if self.phase == Phase::Playing {
                    if input.was_pressed(crate::stealth::LIGHT_KEY) {
                        self.douse();
                    }
                    self.tick_rest_keys(input, dt);
                }
            }
            Phase::Resting { t, kind } => self.tick_resting(kind, t, dt),
            Phase::Leaving { t } => {
                // Hold still, and stop interpolating towards the last step.
                self.hold_still();
                let t = t + dt;
                if t >= FADE_TIME {
                    let travel = std::mem::take(&mut self.travel);
                    // Down the stairs or through a boss's portal, the floor
                    // is done with.
                    if matches!(travel, Travel::Stairs | Travel::ToTown) {
                        let ended = crate::altars::on_floor(&mut self.character);
                        if crate::traits::on_floor(&mut self.character) || ended {
                            self.apply_gear();
                        }
                    }
                    match travel {
                        Travel::Stairs => self.descend(),
                        // The portal back leads to the floor after this one.
                        Travel::ToTown => self.enter_town(self.run.depth.saturating_add(1)),
                        Travel::FromTown => self.leave_town(),
                        Travel::Visit => self.visit_town(),
                    }
                    self.phase = Phase::Arriving { t: 0.0 };
                    // Arrived: the run is kept from here.
                    self.save_now();
                } else {
                    self.phase = Phase::Leaving { t };
                }
            }
            Phase::Arriving { t } => {
                self.fight(input, dt);
                if let Phase::Arriving { .. } = self.phase {
                    let t = t + dt;
                    self.phase = if t >= FADE_TIME {
                        Phase::Playing
                    } else {
                        Phase::Arriving { t }
                    };
                }
            }
            Phase::Dead { t } => {
                self.player.prev_pos = self.player.pos;
                // Bodies settle and the light fails, but nothing fights.
                let mut nowhere = self.player.pos;
                self.combat.tick(
                    &self.floor,
                    &mut nowhere,
                    self.player.forward(),
                    combat::Controls::default(),
                    dt,
                    &mut self.events,
                );
                let t = t + dt;
                self.phase = Phase::Dead { t };
                let on = RESTART_KEYS.iter().any(|&k| input.was_pressed(k))
                    || input.mouse_pressed(MouseButton::Left);
                if t >= DEATH_PAUSE && on {
                    if self.character.permadeath {
                        // On to who is next: the race screen, over the town.
                        self.open_races_after_death();
                    } else {
                        // Not the end of them: they wake in town, and are
                        // kept as they wake.
                        self.wake_in_town();
                        self.save_now();
                        // The click that woke them is not theirs to swing on.
                        self.pause.hide();
                    }
                    return;
                }
            }
        }
        if matches!(self.phase, Phase::Playing | Phase::Arriving { .. }) {
            self.tick_doors(dt);
            self.look_around();
        }
        self.tick_particles(used, dt);
    }

    /// The floor the character faces, whose blows the screens measure the
    /// armour worn against: the one they are on, or in [Town] the one its
    /// portal leads to.
    pub fn facing_depth(&self) -> u32 {
        self.town.as_ref().map_or(self.run.depth, |t| t.leads_to)
    }

    /// Whether the side map or the full map is on show: up, and the player
    /// alive to read it.
    pub fn map_showing(&self) -> bool {
        self.map_up != MapUp::Off && !matches!(self.phase, Phase::Dead { .. })
    }

    /// Puts the full map up, in place of whatever of the player's own is.
    pub fn open_full_map(&mut self) {
        self.inventory_open = false;
        self.character_open = false;
        self.map_up = MapUp::Full;
    }

    /// Takes the full map down for a screen that takes its place. The side
    /// map stays, to be there still when that is closed.
    pub(crate) fn close_full_map(&mut self) {
        if self.map_up == MapUp::Full {
            self.map_up = MapUp::Off;
        }
    }

    /// The map key steps from no map to the side map, the full map and back
    /// to none, and Escape closes either. Not for the dead, over the
    /// inventory or the character screen, or with the eyes shut on a rest.
    /// Play goes on under both.
    fn toggle_map(&mut self, input: &InputState) {
        if self.inventory_open
            || self.character_open
            || matches!(self.phase, Phase::Dead { .. } | Phase::Resting { .. })
        {
            return;
        }
        if input.was_pressed(map_ui::MAP_KEY) {
            self.map_up = self.map_up.next();
        } else if input.was_pressed(KeyCode::Escape) {
            self.map_up = MapUp::Off;
        }
    }

    /// What the map shows of this floor: what has been seen, the player,
    /// the chests, the altars, the levers, the traps they know of, an open
    /// portal, and in [Town] its people.
    fn map_view(&self) -> map_ui::MapView<'_, Floor> {
        map_ui::MapView {
            grid: &self.floor,
            explored: &self.explored,
            pos: self.player.pos,
            forward: self.player.forward(),
            chests: &self.combat.chests,
            altars: &self.combat.altars,
            mimics: self.mimics().map(|e| combat::tile_of(e.pos)).collect(),
            portal: self.portal.as_ref().map(|p| p.pos),
            levers: self.doors.marks(&self.floor),
            people: self.town.as_ref().map_or(&[], |t| t.npcs.as_slice()),
            traps: &self.combat.traps,
        }
    }

    /// What the use key would do right now, as a prompt for the player.
    /// Secret doors never prompt: finding them is the player's job.
    pub fn prompt(&self) -> Option<String> {
        if !self.can_use() {
            return None;
        }
        if let Some(prompt) = self.loot_prompt() {
            return Some(prompt);
        }
        let altar = self.altar_in_reach().map(|i| self.combat.altars[i].spent);
        if altar == Some(false) {
            return Some("E  Altar".to_string());
        }
        if let Some(prompt) = self.town_prompt() {
            return Some(prompt);
        }
        if !self.on_stairs() {
            let spent = altar.map(|_| "The altar is spent".to_string());
            let torch = || {
                self.torch_in_reach()
                    .map(|_| "E  Put out the torch".to_string())
            };
            return self.door_prompt().or(spent).or_else(torch);
        }
        Some(if self.combat.boss_alive() {
            "The way down is sealed".to_string()
        } else {
            "E  Descend".to_string()
        })
    }

    /// The floor's name, e.g. "Layer 1  Floor 2/5", or the town's.
    pub fn floor_label(&self) -> String {
        if self.town.is_some() {
            return town::NAME.to_string();
        }
        format!(
            "Layer {}  Floor {}/{}",
            self.run.layer(),
            self.run.floor_in_layer(),
            FLOORS_PER_LAYER
        )
    }

    /// What the floor underfoot is cut from (in [Town], nothing asks).
    fn stratum(&self) -> &'static crate::strata::StratumDef {
        crate::strata::Stratum::at(self.floor.depth).def()
    }

    /// How far the character got, e.g. "Level 4 Orc Barbarian": what the
    /// death screen says of them.
    pub fn level_label(&self) -> String {
        format!(
            "Level {} {}",
            self.character.level,
            self.character.race.and_class(self.character.class)
        )
    }

    /// A word for what kind of floor this is: an ordinary one goes by the
    /// name of the stratum it lies in.
    pub fn floor_kind_label(&self) -> Option<&'static str> {
        match self.floor.kind {
            dungeon::FloorKind::Normal => Some(self.stratum().name),
            dungeon::FloorKind::SubBoss => Some("Something strong lurks here"),
            dungeon::FloorKind::Boss => Some("The layer's master waits"),
            dungeon::FloorKind::Town => Some("Nothing hunts you here"),
        }
    }

    /// How visible the arrival banner is, 0 to 1: full, then fading out over
    /// its last second.
    pub fn banner_alpha(&self) -> f32 {
        if !matches!(self.phase, Phase::Playing | Phase::Arriving { .. }) {
            return 0.0;
        }
        (BANNER_TIME - self.on_floor_for).clamp(0.0, 1.0)
    }

    /// Adds everything that is not the floor itself to `scene`: enemies,
    /// chests, altars, props, traps, the held weapon, the wall torches with
    /// their light, a portal if one is open, in [Town] its people and
    /// fixtures, and what particles fly.
    pub fn draw_scene(&self, scene: &mut Scene, alpha: f32) {
        let Some(models) = &self.models else { return };
        let p = self.player.interpolated_pos(alpha);
        let eye = Vec3::new(p.x, self.player.eyes, p.y);
        torches::draw(
            scene,
            models,
            &self.torches,
            match self.town {
                Some(_) => torches::TORCH_LIGHT,
                None => self.stratum().torch_light,
            },
            eye,
            self.time,
            self.brightness(),
        );
        crate::breath::draw(
            scene,
            models,
            &self.combat,
            &self.floor,
            eye,
            alpha,
            self.time,
            self.brightness(),
        );
        crate::gobs::draw(
            scene,
            models,
            &self.combat,
            eye,
            alpha,
            self.time,
            self.brightness(),
        );
        let moving = self.player.pos.distance_squared(self.player.prev_pos) > 1e-8;
        // A torch in the off hand shows, burning, whatever else is carried.
        let torch = self
            .character
            .inventory
            .equipped(items::Slot::OffHand)
            .and_then(items::Item::light)
            == Some(items::LightSource::Torch)
            && !self.doused;
        // The hand that fires a flintlock puts the torch away to do it.
        let shot = crate::flintlock::shown(&self.character);
        actors::draw(
            scene,
            models,
            &self.combat,
            eye,
            self.held_arm(),
            &self.held_charm(),
            torch && shot.is_none(),
            &self.flashes,
            alpha,
            self.time,
            moving,
            self.brightness(),
        );
        let stratum = crate::strata::Stratum::at(self.floor.depth);
        crate::burrow::draw(scene, models, &self.combat, stratum, alpha, self.time);
        if let Some(age) = shot {
            crate::flintlock::draw(
                scene,
                models,
                &self.combat.fighter,
                self.held_form().map(crate::forms::Form::kind),
                age,
                self.time,
                moving,
            );
        }
        decor::draw(scene, models, &self.combat.props, p);
        let altars = &self.combat.altars;
        decor::draw_altars(scene, models, altars, eye, self.time, self.brightness());
        crate::doors::draw(scene, models, &self.floor, &self.doors, p);
        let stratum = crate::strata::Stratum::at(self.floor.depth);
        crate::traps::draw(scene, models, &self.combat.traps, stratum, p);
        crate::traps::draw_hazards(
            scene,
            models,
            &self.combat,
            &self.floor,
            eye,
            self.time,
            self.brightness(),
        );
        if let Some(town) = &self.town {
            for npc in &town.npcs {
                town_art::draw_npc(scene, models, npc, eye, self.time);
            }
            for fixture in &town.fixtures {
                town_art::draw_fixture(scene, models, fixture, eye, self.time, self.brightness());
            }
            crate::town_mesh::draw_windows(
                scene,
                models,
                &town.windows,
                self.time,
                self.brightness(),
            );
        }
        if let Some(portal) = &self.portal {
            town_art::draw_portal(scene, models, portal, self.time, self.brightness());
        }
        for lying in self.ground.items() {
            actors::draw_ground_item(scene, models, &lying.item, lying.pos, self.time);
        }
        let forward = self.player.forward();
        self.particles
            .draw(scene, models, eye, forward, alpha, self.brightness());
    }

    /// Draws the heads-up display, or the screen before a run if one is up.
    pub fn draw_ui(&self, ui: &mut Ui) {
        if let Some(menu) = self.session.menu {
            self.draw_menu(ui, menu);
            return;
        }
        ui.at_least(hud::LEAST, |ui| self.draw_hud(ui));

        if self.inventory_open {
            self.screen.draw(ui, &self.character, self.facing_depth());
        }
        if self.character_open {
            self.character_screen
                .draw(ui, &self.character, &self.sheet());
        }
        if let (Some(role), Some(town)) = (self.dealing, &self.town) {
            match role {
                Role::Merchant => {
                    let depth = self.facing_depth();
                    self.shop.draw(ui, &self.character, &town.stock, depth);
                }
                Role::Jeweller => {
                    let depth = self.facing_depth();
                    self.jeweller.draw(ui, &self.character, &town.jewels, depth);
                }
                Role::Smuggler => {
                    let depth = self.facing_depth();
                    let goods = &town.contraband;
                    self.smuggler.draw(ui, &self.character, goods, depth);
                }
                Role::Trainer => self.trainer.draw(ui, &self.character),
            }
        }

        self.draw_bargain(ui);

        if let Phase::Dead { t } = self.phase {
            ui.at_least(hud::LEAST, |ui| self.draw_death(ui, t));
        }

        if self.pause.open {
            self.pause.draw(ui, &self.prefs.values);
            crate::settings_ui::draw_seed(ui, self.run.seed);
        }
    }

    /// What lies over the view in play: the HUD and the map.
    fn draw_hud(&self, ui: &mut Ui) {
        hud::draw_floor_label(ui, &self.floor_label());
        let screen_up = self.inventory_open
            || self.character_open
            || self.dealing.is_some()
            || self.bargain.is_some();
        let map = match self.map_up {
            _ if !self.map_showing() => MapUp::Off,
            // Under a screen it would show through at the edges.
            MapUp::Side if screen_up => MapUp::Off,
            up => up,
        };

        // The full map covers where the banner goes.
        let banner = self.banner_alpha();
        if banner > 0.0 && map != MapUp::Full {
            let (label, kind) = (self.floor_label(), self.floor_kind_label());
            let calm = matches!(
                self.floor.kind,
                dungeon::FloorKind::Normal | dungeon::FloorKind::Town
            );
            hud::draw_banner(ui, &label, kind, calm, banner);
        }
        if let Some(prompt) = self.prompt() {
            hud::draw_prompt(ui, &prompt);
        }

        // The enemy in the player's sights, top centre.
        if matches!(self.phase, Phase::Playing | Phase::Arriving { .. })
            && let Some(enemy) = hud::focused_enemy(
                &self.combat.enemies,
                &self.floor,
                self.player.pos,
                self.player.forward(),
            )
        {
            hud::draw_enemy_bar(ui, enemy);
        }

        // Health, stamina, mana and the weapon in hand, bottom left.
        let fighter = &self.combat.fighter;
        let weapon = self.character.inventory.equipped(items::Slot::MainHand);
        let alarms = hud::Alarms {
            fizzle: self.fizzle > 0.0,
            winded: self.winded > 0.0,
        };
        hud::draw_vitals(ui, fighter, alarms, weapon);
        hud::draw_belt(ui, &self.character.inventory, self.effects.sight_left());
        hud::draw_coats(ui, fighter.coated, fighter.oiled);
        hud::draw_rest(ui, &self.rest_view());
        if self.town.is_none() {
            hud::draw_eye(ui, self.lit(), !self.combat.unnoticed());
        }
        hud::draw_skills(ui, fighter);
        hud::draw_perk_lights(ui, &self.perk_lights);
        hud::draw_experience(ui, &self.character, fighter, &self.xp_feed);
        let (w, h) = ui.size();
        let (fw, fh) = crate::grid::TileGrid::size(&self.floor);
        let under = if map == MapUp::Side {
            map_ui::FullMapLayout::side(w, h, fw, fh).view
        } else {
            map_ui::MinimapLayout::new(w, h).frame
        };
        hud::draw_purse(ui, self.character.currency, &self.coin_feed, under);
        if let Some(gauge) = crate::traits::gauge(&self.character) {
            hud::draw_trait(ui, &gauge);
        }
        hud::draw_enchants(ui, &self.character, fighter);

        // The map: the minimap top right, the side map in its place, or the
        // full map over the middle.
        let view = self.map_view();
        match map {
            MapUp::Off => map_ui::draw_minimap(ui, &view),
            MapUp::Side => map_ui::draw_side_map(ui, &view),
            MapUp::Full => map_ui::draw_full_map(ui, &view),
        }

        // What just happened, over whichever map is up.
        if let Some((text, left)) = &self.notice
            && matches!(self.phase, Phase::Playing | Phase::Arriving { .. })
        {
            let alpha = (left / NOTICE_FADE).clamp(0.0, 1.0);
            if map == MapUp::Full {
                map_ui::draw_full_notice(ui, (fw, fh), text, alpha);
            } else {
                hud::draw_notice(ui, text, hud::notice_rect(w, h, text).y, alpha);
            }
        }

        // A blood wash when hurt.
        let hurt = (fighter.hurt / crate::combat::HURT_TIME).clamp(0.0, 1.0);
        if hurt > 0.0 {
            ui.fill_screen(hud::BLOOD.with_alpha(0.3 * hurt));
        }
    }

    /// The death screen, `t` seconds after the death.
    fn draw_death(&self, ui: &mut Ui, t: f32) {
        let (w, h) = (ui.width() as f32, ui.height() as f32);
        let dark = Color::rgb8(34, 10, 8);
        ui.fill_screen(dark.with_alpha(0.6 * (t / DEATH_PAUSE).min(1.0)));
        let y = (h * 0.3).round();
        let cx = (w / 2.0).round();
        let s = hud::scale(ui);
        // Death is the end of them, or they have only fallen.
        let for_good = self.character.permadeath;
        let title = if for_good {
            "YOU DIED"
        } else {
            crate::revive::FELL
        };
        ui.text_centered_spaced(cx, y, 5 * s, 6 * s, hud::TEXT_BLOOD, title);
        let label = self.floor_label().to_uppercase();
        let k = s as f32;
        ui.text_centered_spaced(cx, y + 80.0 * k, s, 3 * s, hud::TEXT, &label);
        let reached = self.level_label().to_uppercase();
        ui.text_centered_spaced(cx, y + 100.0 * k, s, 3 * s, hud::TEXT_DIM, &reached);
        let slain = format!("ENEMIES SLAIN  {}", self.kills);
        ui.text_centered_spaced(cx, y + 120.0 * k, s, 3 * s, hud::TEXT_DIM, &slain);
        let carried = crate::purse::carry_over(self.character.currency);
        let coin = if for_good {
            (carried > 0).then(|| format!("COIN PASSED ON  {carried}"))
        } else {
            crate::revive::loss_line(self.character.currency)
        };
        if let Some(coin) = coin {
            ui.text_centered_spaced(cx, y + 140.0 * k, s, 3 * s, hud::TEXT_DIM, &coin);
        }
        if t >= DEATH_PAUSE {
            let again = if for_good {
                "ENTER  BEGIN AGAIN"
            } else {
                crate::revive::WAKE_PROMPT
            };
            ui.text_centered_spaced(cx, y + 165.0 * k, 2 * s, 4 * s, hud::TEXT, again);
        }
    }

    /// The camera and lighting for this moment, with the fight's small
    /// camera cues on top (see [`camera_cue`]).
    pub fn frame_params(&self, alpha: f32) -> FrameParams {
        let mut f = frame_params(
            &self.player,
            alpha,
            self.time,
            self.brightness(),
            self.light(),
        );
        if self.town.is_some() {
            // Under the open sky: night air, not the dungeon's murk.
            let brightness = self.brightness();
            f.lighting.ambient = TOWN_AMBIENT * brightness;
            f.lighting.actors.held = TOWN_HELD_AMBIENT;
            f.lighting.fog_color = TOWN_SKY.horizon * brightness;
            f.lighting.fog_start = TOWN_FOG_START;
            f.lighting.fog_end = TOWN_FOG_END;
            f.lighting.sky = Some(engine::Sky {
                cloud_drift: self.time * TOWN_CLOUD_DRIFT,
                ..TOWN_SKY.dimmed(brightness)
            });
        } else {
            let brightness = self.brightness();
            let stratum = self.stratum();
            f.lighting.ambient = stratum.ambient * brightness;
            f.lighting.fog_color = stratum.fog_color * brightness;
            f.lighting.fog_start = stratum.fog_start;
            f.lighting.fog_end = stratum.fog_end;
        }
        let (dip, nod) = camera_cue(&self.combat.fighter);
        // Sat down to a rest, the view is nearer the floor: by as much of
        // their height, however tall.
        let sat = match self.phase {
            Phase::Resting { t, kind } => {
                let sinks = crate::rest::SIT * self.player.eyes / EYE_HEIGHT;
                sinks * crate::rest::settled(kind, t)
            }
            _ => 0.0,
        };
        let stands = self.player.interpolated_pos(alpha);
        let lift = crate::burrow::underfoot(&self.combat, stands, alpha, self.time);
        f.camera.position.y += lift - dip - sat;
        f.camera.pitch -= nod;
        f
    }
}

// Experience: what the player's deeds earn, and what a new level brings.
impl World {
    /// Gives the player the experience `deed` is worth on this floor, and
    /// makes something of it if that brings a new level, and the coin it
    /// pays. `key` names the deed (the loot seed of the enemy or chest, or
    /// [`crate::purse::door_key`] of a secret door), so each pays the same
    /// whatever the order they are done in. Returns the experience gained.
    pub fn award(&mut self, deed: Deed, key: u64) -> u64 {
        let held = self.character.currency;
        let xp = self.award_plundered(deed, key, false, 1.0);
        self.hear_find(held);
        xp
    }

    /// [`World::award`], for a kill Plunder may have marked (`plundered`,
    /// see [`plundered`]). What is worn makes the coin and the experience
    /// worth more (modifiers, and Plunder); what is left over of a
    /// whole coin or point is drawn from the deed's own coin stream, after
    /// its coin is rolled, so the roll itself is as it was. A kill's coin is
    /// worth `bounty` times as much on top (see
    /// [`crate::flintlock::bounty`]). The coin is not heard yet: see
    /// [`World::hear_find`].
    fn award_plundered(&mut self, deed: Deed, key: u64, plundered: bool, bounty: f64) -> u64 {
        let mut rng = crate::purse::rng_for(self.run.seed, self.run.depth, key);
        let coins = crate::purse::coins(deed, self.run.depth, &mut rng);
        let race = self.character.race.def();
        let by = crate::purse::found(&self.character, plundered) * bounty * f64::from(race.coin);
        let coins = crate::growth::grow(coins, by, &mut rng);
        // A Master's Disciple finds none of it, and learns twice as much.
        let coins = (coins as f64 * crate::traits::finds_coin(&self.character)).round() as u64;
        let xp = deed.xp(self.run.depth);
        let by = f64::from(crate::traits::boons(&self.character).learning)
            * crate::traits::learning(&self.character)
            * f64::from(race.learning);
        let xp = crate::growth::grow(xp, by, &mut rng);
        self.gain_xp(xp);
        self.earn(coins);
        xp
    }

    /// Adds `coins` to the player's purse, shown on the HUD.
    pub fn earn(&mut self, coins: u64) {
        if coins == 0 {
            return;
        }
        self.character.currency = self.character.currency.saturating_add(coins);
        self.coin_feed
            .note(i64::try_from(coins).unwrap_or(i64::MAX));
    }

    /// A blow has hurt the player, and a relic of theirs lets some of their
    /// coin go for it ([`crate::purse::spilt`]).
    fn spill(&mut self) {
        let coins = crate::purse::spilt(&self.character);
        if coins == 0 {
            return;
        }
        self.character.currency = self.character.currency.saturating_sub(coins);
        self.coin_feed
            .note(-i64::try_from(coins).unwrap_or(i64::MAX));
        let relic = crate::sigils::Sigil::Relic;
        self.perk_lights.light(relic);
    }

    /// Plays the sound of the coin found since the purse held `held`, all of
    /// it as one find.
    fn hear_find(&mut self, held: u64) {
        let found = self.character.currency.saturating_sub(held);
        if let Some(cue) = crate::sound::find_cue(found) {
            let me = crate::sound::Listener::of(&self.player);
            self.sfx.play(cue, me, false);
        }
    }

    /// Gives the player the experience and the coin of every enemy slain
    /// this tick, with Plunder's on the kills it marked. Several slain at
    /// once are heard as one find, as big as all their coin together.
    pub(crate) fn award_kills(&mut self) {
        let slain: Vec<(Deed, u64, bool, f64)> = self
            .events
            .iter()
            .enumerate()
            .filter_map(|(i, e)| match *e {
                Event::EnemyDied {
                    kind,
                    elite,
                    loot_seed,
                    ..
                } => Some((
                    Deed::Slew { kind, elite },
                    loot_seed,
                    plundered(&self.events, i),
                    crate::flintlock::bounty(&self.events, i),
                )),
                _ => None,
            })
            .collect();
        let held = self.character.currency;
        for (deed, key, plundered, bounty) in slain {
            self.award_plundered(deed, key, plundered, bounty);
        }
        self.hear_find(held);
    }

    /// Gives the player `xp` experience. A new level is shown on the HUD
    /// (through the feed) and heard; its attribute points wait on the
    /// character sheet, and the HUD keeps saying so until they are spent.
    pub fn gain_xp(&mut self, xp: u64) {
        let levels = self.character.gain_xp(xp);
        self.xp_feed.gain(xp, levels);
        if levels > 0 {
            // Some hands are the better for every level (`crate::mastery`).
            self.apply_gear();
            self.lift();
        }
        if levels > 0
            && let Some(cue) = crate::sound::level_up_cue()
        {
            let me = crate::sound::Listener::of(&self.player);
            self.sfx.play(cue, me, false);
        }
    }
}

/// How rare something that landed on the floor is, a relic over any other
/// legendary, and where it lies.
pub(crate) type Landed = ((items::Rarity, bool), Vec2);

/// The rarer of two finds, the first if they are as rare.
fn finer(a: Option<Landed>, b: Option<Landed>) -> Option<Landed> {
    match (a, b) {
        (Some(x), Some(y)) if y.0 > x.0 => Some(y),
        (a, b) => a.or(b),
    }
}

// Loot in the world: what drops, what chests hold, and picking it all up.
impl World {
    /// The rng a loot roll on this floor takes, from the `loot_seed` fixed
    /// for its enemy or chest when the floor was populated.
    pub(crate) fn loot_rng(&self, loot_seed: u64) -> Rng {
        Rng::for_floor(self.run.seed, self.run.depth, loot_seed)
    }

    /// This floor's chests, altars and standing props, each a centre and a
    /// radius, which nothing may land in.
    fn solids(&self) -> Vec<(Vec2, f32)> {
        self.combat.solids().collect()
    }

    /// Rolls the loot of every enemy slain this tick, and of every barrel,
    /// crate and urn smashed, and lays it where each fell.
    fn drop_enemy_loot(&mut self) {
        let slain: Vec<_> = self
            .events
            .iter()
            .filter_map(|e| match *e {
                Event::EnemyDied {
                    kind,
                    elite,
                    pos,
                    loot_seed,
                } => Some((loot::Source::Enemy { kind, elite }, pos, loot_seed)),
                Event::PropBroken {
                    kind,
                    pos,
                    loot_seed,
                } => kind.holds().map(|source| (source, pos, loot_seed)),
                _ => None,
            })
            .collect();
        let mut best = None;
        for (source, pos, loot_seed) in slain {
            let mut rng = self.loot_rng(loot_seed);
            let mut items = loot::roll(
                source,
                self.run.depth,
                crate::classes::Wearer::of(&self.character),
                &mut rng,
                &mut self.ids,
            );
            // A Big Game Hunter's trophy, with whatever else the boss had.
            if let loot::Source::Enemy { kind, .. } = source
                && crate::traits::leaves_trophy(&self.character, kind)
            {
                items.push(loot::trophy(
                    self.character.class,
                    self.run.depth,
                    &mut rng,
                    &mut self.ids,
                ));
            }
            if let loot::Source::Enemy { kind, .. } = source {
                items.extend(self.boss_relic(kind, loot_seed));
            }
            let toward = self.player.pos - pos;
            best = finer(best, self.lay_find(pos, toward, items));
        }
        self.hear_drop(best);
    }

    /// The relic an enemy of `kind`, slain, leaves (spec 4.5): a layer's
    /// boss on its own floor leaves the one dealt to that layer
    /// ([`relics::dealt`]) half of the time. From a stream of its own, so
    /// the rest of what it leaves is as it would be without. A layer past
    /// the end of the deal has none.
    fn boss_relic(&mut self, kind: combat::EnemyKind, loot_seed: u64) -> Option<Item> {
        let mut rng = self.loot_rng(loot_seed ^ RELIC_SALT);
        if !kind.is_boss()
            || self.run.floor_in_layer() != FLOORS_PER_LAYER
            || !rng.chance(RELIC_CHANCE)
        {
            return None;
        }
        let who = crate::classes::Wearer::of(&self.character);
        let relic = relics::dealt(self.run.seed, who, self.run.layer() as usize)?;
        let depth = self.run.depth;
        Some(loot::relic(relic, who, depth, &mut rng, &mut self.ids))
    }

    /// [`World::lay`], for what the dungeon gives and not what the player
    /// throws away: hands back the best of it, and where that landed.
    pub(crate) fn lay_find(
        &mut self,
        origin: Vec2,
        toward: Vec2,
        items: Vec<Item>,
    ) -> Option<Landed> {
        let rarity = |i: &Item| (i.rarity, Relic::of_item(i).is_some());
        let rarities: Vec<_> = items.iter().map(rarity).collect();
        let spots = self.lay(origin, toward, items);
        rarities.into_iter().zip(spots).map(Some).fold(None, finer)
    }

    /// Plays the landing of the best find of a tick, if it is a rare one.
    pub(crate) fn hear_drop(&mut self, best: Option<Landed>) {
        let me = crate::sound::Listener::of(&self.player);
        if let Some(((rarity, relic), pos)) = best
            && let Some(cue) = crate::sound::drop_cue(rarity, relic, pos, me.pos)
        {
            let hidden = !combat::line_of_sight(&self.floor, me.pos, pos);
            self.sfx.play(cue, me, hidden);
        }
    }

    /// Lays `items` on the floor around `origin`, towards `toward`.
    fn lay(&mut self, origin: Vec2, toward: Vec2, items: Vec<Item>) -> Vec<Vec2> {
        let solids = self.solids();
        self.ground
            .scatter(&self.floor, &solids, origin, toward, items)
    }

    /// Puts `items` on the floor just in front of the player, or at their
    /// feet if a wall is that close.
    pub fn drop_at_feet(&mut self, items: Vec<Item>) {
        if items.is_empty() {
            return;
        }
        let pos = self.player.pos;
        let forward = self.player.forward();
        let ahead = pos + forward * DROP_AHEAD;
        let origin =
            if interact::facing_tile(&self.floor, pos, forward, DROP_AHEAD + ground::CLEARANCE)
                .is_none()
            {
                ahead
            } else {
                pos
            };
        self.lay(origin, forward, items);
    }

    /// The shut chest the player is reaching for, as an index into
    /// [`Combat::chests`].
    pub fn chest_in_reach(&self) -> Option<usize> {
        let shut: Vec<usize> = (0..self.combat.chests.len())
            .filter(|&i| !self.combat.chests[i].is_open())
            .collect();
        interact::reaching_for(
            &self.floor,
            self.player.pos,
            self.player.forward(),
            interact::REACH,
            shut.iter()
                .map(|&i| (self.combat.chests[i].pos, combat::CHEST_RADIUS)),
        )
        .map(|k| shut[k])
    }

    /// The altar the player is reaching for, spent or not, as an index into
    /// [`Combat::altars`].
    pub fn altar_in_reach(&self) -> Option<usize> {
        let altars = self.combat.altars.iter();
        interact::reaching_for(
            &self.floor,
            self.player.pos,
            self.player.forward(),
            interact::REACH,
            altars.map(|a| (a.pos, combat::ALTAR_RADIUS)),
        )
    }

    /// Stands an altar before the player, facing them and in their reach,
    /// for a picture or a trial (`--altar`), on a floor that has none.
    /// False if there is no room for one there, or this is [Town].
    pub fn stand_altar(&mut self) -> bool {
        // Never the player's own tile, whichever way they look across it.
        const AHEAD: f32 = 1.45;
        if self.town.is_some() {
            return false;
        }
        if !self.combat.altars.is_empty() {
            return true;
        }
        let me = self.player.pos;
        let toward = -self.player.forward();
        let pos = me - toward * AHEAD;
        let (x, y) = combat::tile_of(pos);
        let radius = combat::ALTAR_RADIUS;
        let mut solids = self.combat.solids();
        let clear = self.floor.tile(x, y) == Tile::Floor
            && !crate::collision::overlaps_wall(&self.floor, pos, radius)
            && combat::line_of_sight(&self.floor, me, pos)
            && !solids.any(|(centre, r)| centre.distance(pos) < r + radius);
        drop(solids);
        if clear {
            self.combat.altars.push(crate::altars::Altar {
                pos,
                yaw: toward.x.atan2(-toward.y),
                seed: self.run.seed,
                spent: false,
            });
            decor::clear_litter(&mut self.litter, pos);
            self.mesh_dirty = true;
            self.combat.ground_changed();
        }
        clear
    }

    /// Everything on the floor that is passing for a chest.
    fn mimics(&self) -> impl Iterator<Item = &combat::Enemy> {
        self.combat.enemies.iter().filter(|e| e.disguised())
    }

    /// What the player takes for a shut chest in their reach and is none,
    /// as an index into [`Combat::enemies`].
    fn mimic_in_reach(&self) -> Option<usize> {
        let enemies = &self.combat.enemies;
        let posing: Vec<usize> = (0..enemies.len())
            .filter(|&i| enemies[i].disguised())
            .collect();
        interact::reaching_for(
            &self.floor,
            self.player.pos,
            self.player.forward(),
            interact::REACH,
            posing
                .iter()
                .map(|&i| (enemies[i].pos, combat::CHEST_RADIUS)),
        )
        .map(|k| posing[k])
    }

    /// The item on the floor the player is reaching for, as an index into
    /// [`Ground::items`].
    pub fn item_in_reach(&self) -> Option<usize> {
        self.ground
            .in_reach(&self.floor, self.player.pos, self.player.forward())
    }

    /// The use key's first two duties: take an item in reach, else open a
    /// chest in reach. `None` if neither is there to do.
    fn use_on_loot(&mut self) -> Option<Used> {
        if let Some(i) = self.item_in_reach() {
            return Some(self.pick_up(i));
        }
        if let Some(i) = self.chest_in_reach() {
            return Some(self.open_chest(i));
        }
        self.mimic_in_reach().map(|i| {
            // Heard and seen with the next tick's events, as this one's
            // are done with.
            self.combat.spring(i, self.player.pos, &mut self.thrown);
            Used::Sprung
        })
    }

    /// What the use key would do to loot right now, as a prompt.
    fn loot_prompt(&self) -> Option<String> {
        if let Some(i) = self.item_in_reach() {
            let name = self.ground.get(i).map_or("", |g| g.item.name.as_str());
            return Some(format!("E  Take {name}"));
        }
        let chest = self.chest_in_reach().or_else(|| self.mimic_in_reach());
        chest.map(|_| "E  Open chest".to_string())
    }

    /// Picks up the item at `index` on the floor: onto the belt if it is a
    /// consumable and there is room, else into the pack. With no room it
    /// stays where it lies.
    pub fn pick_up(&mut self, index: usize) -> Used {
        let Some(lying) = self.ground.take(index) else {
            return Used::Nothing;
        };
        let (id, pos) = (lying.item.id, lying.pos);
        let name = lying.item.name.clone();
        let cue = crate::sound::handle_cue(&lying.item, crate::sound::Handling::Taken);
        match ground::stow(&mut self.character.inventory, lying.item) {
            Ok(_) => {
                self.notify(format!("Took {name}"));
                let me = crate::sound::Listener::of(&self.player);
                self.sfx.play(cue, me, false);
                Used::Took(id)
            }
            Err(item) => {
                self.ground.put(GroundItem { item, pos });
                self.notify(items::InvError::BackpackFull.message());
                Used::PackFull
            }
        }
    }

    /// Opens the chest at `index` and spills what it holds onto the floor
    /// beside it, on the player's side. A chest opens only once.
    pub fn open_chest(&mut self, index: usize) -> Used {
        let Some(chest) = self.combat.chests.get_mut(index) else {
            return Used::Nothing;
        };
        if !chest.open() {
            return Used::Nothing;
        }
        let (pos, tile, loot_seed) = (chest.pos, chest.tile, chest.loot_seed);
        let secret = self.chest_is_secret(tile);
        let mut rng = self.loot_rng(loot_seed);
        let items = loot::roll(
            loot::Source::Chest { secret },
            self.run.depth,
            crate::classes::Wearer::of(&self.character),
            &mut rng,
            &mut self.ids,
        );
        let toward = (self.player.pos - pos).try_normalize().unwrap_or(Vec2::Y);
        let beside = pos + toward * (combat::CHEST_RADIUS + ground::CLEARANCE + 0.05);
        let best = self.lay_find(beside, toward, items);
        self.hear_drop(best);
        self.award(Deed::OpenedChest, loot_seed);
        Used::OpenedChest(index)
    }

    /// Slays every enemy on the floor and opens every chest, lids right back,
    /// leaving all their loot lying about. An aid for picturing and trying
    /// out drops, not part of play.
    pub fn loot_everything(&mut self) {
        let slain = std::mem::take(&mut self.combat.enemies);
        self.kills += slain.len() as u32;
        self.events = slain
            .iter()
            .map(|e| Event::EnemyDied {
                kind: e.kind,
                elite: e.elite,
                pos: e.pos,
                loot_seed: e.loot_seed,
            })
            .collect();
        self.drop_enemy_loot();
        self.award_kills();
        self.events.clear();
        if let Some(boss) = slain.iter().find(|e| e.kind.is_boss()) {
            self.open_portal(boss.pos);
            // Long open, for the picture.
            if let Some(portal) = &mut self.portal {
                portal.age = town::PORTAL_OPEN_TIME;
            }
        }
        for i in 0..self.combat.chests.len() {
            self.open_chest(i);
            self.combat.chests[i].opened = Some(combat::CHEST_OPEN_TIME);
        }
    }

    /// Whether the chest on `tile` stands in a secret room.
    fn chest_is_secret(&self, tile: (i32, i32)) -> bool {
        u32::try_from(tile.0)
            .ok()
            .zip(u32::try_from(tile.1).ok())
            .and_then(|(x, y)| self.floor.room_at(x, y))
            .is_some_and(|room| room.secret)
    }
}

/// Whether the death reported at `index` of `events` was by magic: of all
/// that can deal one, only a bolt, or its blast, is, and a Nova, and the
/// blast of a passive.
pub fn slain_by_magic(events: &[Event], index: usize) -> bool {
    slain_by(events, index) == Some(ShotKind::Bolt)
}

/// The kind of shot that dealt the death reported at `index` of `events`,
/// or nothing if a swing did. The blow that dealt it is the next swing or
/// shot to be reported (see [`Event::Struck`]), a blast that is no bolt's
/// counting as one.
pub fn slain_by(events: &[Event], index: usize) -> Option<ShotKind> {
    events
        .iter()
        .skip(index + 1)
        .find_map(|e| match e {
            Event::SwingHit { .. } | Event::SwingMissed => Some(None),
            Event::ShotHit { kind, .. } | Event::ShotSpent { kind, .. } => Some(Some(*kind)),
            Event::Blast { .. }
            | Event::SkillEnded {
                skill: crate::skills::Skill::Nova,
            } => Some(Some(ShotKind::Bolt)),
            _ => None,
        })
        .flatten()
}

/// Whether the kill reported at `index` of `events` was marked by Plunder:
/// made by the chain's finisher or a heavy with Plunder worn. Combat says so
/// with an [`Event::Proc`] after the kill's [`Event::EnemyDied`] and before
/// any other.
pub fn plundered(events: &[Event], index: usize) -> bool {
    events
        .iter()
        .skip(index + 1)
        .take_while(|e| !matches!(e, Event::EnemyDied { .. }))
        .any(|e| {
            matches!(
                e,
                Event::Proc {
                    enchant: crate::enchants::Enchant::Plunder
                }
            )
        })
}

/// How far in front of the player an item thrown out of the pack lands.
const DROP_AHEAD: f32 = 0.6;

/// What the player asks of their fighting kit this tick: attack on the left
/// mouse button or F, guard on the right mouse button or Q, dodge on Space.
/// `move_dir` is where the movement keys point on the ground, and `sprint`
/// whether the player is sprinting.
pub fn read_controls(input: &InputState, move_dir: Vec2, sprint: bool) -> combat::Controls {
    let any = |keys: &[KeyCode], f: &dyn Fn(KeyCode) -> bool| keys.iter().any(|&k| f(k));
    combat::Controls {
        attack_pressed: input.mouse_pressed(MouseButton::Left)
            || any(&ATTACK_KEYS, &|k| input.was_pressed(k)),
        attack_held: input.mouse_held(MouseButton::Left)
            || any(&ATTACK_KEYS, &|k| input.is_held(k)),
        guard: input.mouse_held(MouseButton::Right) || any(&GUARD_KEYS, &|k| input.is_held(k)),
        dodge: input.was_pressed(DODGE_KEY),
        move_dir,
        sprint,
        skill: SKILL_KEYS.iter().position(|&k| input.was_pressed(k)),
    }
}

/// The camera's small part in the fight: how far it dips (world units) and
/// nods down (radians) right now. A dodge ducks the head through it; a
/// broken guard jolts it down and lets it come back up; a war cry shudders
/// it, swelling as the bellow comes and dying away after. A whirl leaves
/// it be: the blade goes round, not the head.
pub fn camera_cue(fighter: &combat::Fighter) -> (f32, f32) {
    use std::f32::consts::PI;
    if fighter.acting == Some(crate::skills::Skill::WarCry) {
        let (windup, recover) = fighter.swing_times();
        let (k, t) = match fighter.swing {
            combat::Swing::WindingUp { t } => ((t / windup.max(1e-3)).clamp(0.0, 1.0), t),
            combat::Swing::Recovering { t } => {
                (1.0 - (t / recover.max(1e-3)).clamp(0.0, 1.0), windup + t)
            }
            combat::Swing::Ready => (0.0, 0.0),
        };
        let k = k * k;
        return (
            0.006 * k * (t * 2.0 * PI * 23.0).sin(),
            0.012 * k * (t * 2.0 * PI * 17.0).sin(),
        );
    }
    match fighter.stance {
        combat::Stance::Dodging { t, .. } => {
            let k = (t / combat::DODGE_TIME).clamp(0.0, 1.0);
            (0.06 * (PI * k).sin(), 0.0)
        }
        combat::Stance::Broken { t } => {
            let age = (combat::GUARD_BREAK_TIME - t).max(0.0);
            let k = (age / 0.05).min(1.0) * (t / combat::GUARD_BREAK_TIME).clamp(0.0, 1.0);
            (0.02 * k, 0.07 * k)
        }
        _ => (0.0, 0.0),
    }
}

/// Reads movement keys: WASD or arrows, Shift to run.
pub fn read_intent(input: &InputState) -> MoveIntent {
    let axis = |pos: [KeyCode; 2], neg: [KeyCode; 2]| {
        let held = |keys: [KeyCode; 2]| keys.iter().any(|&k| input.is_held(k));
        f32::from(u8::from(held(pos))) - f32::from(u8::from(held(neg)))
    };
    MoveIntent {
        forward: axis(
            [KeyCode::KeyW, KeyCode::ArrowUp],
            [KeyCode::KeyS, KeyCode::ArrowDown],
        ),
        strafe: axis(
            [KeyCode::KeyD, KeyCode::ArrowRight],
            [KeyCode::KeyA, KeyCode::ArrowLeft],
        ),
        run: input.is_held(KeyCode::ShiftLeft) || input.is_held(KeyCode::ShiftRight),
    }
}

// The atmosphere (docs/ART.md 2.4): darkness is the rule and firelight the
// exception. Small warm pools under the wall torches, and round the player
// only what a torch in the off hand or a lantern at the belt gives, in a
// deep brown-black murk that is never pure black. Colours are linear RGB.

/// The faint olive-brown light everything gets, lit or not: just enough
/// that an unlit wall is a dim shape rather than a hole, and never blue.
/// A test keeps it (and the fog) under a ceiling, so the dark stays dark.
pub const AMBIENT: Vec3 = Vec3::new(0.0163, 0.0147, 0.0121);
/// The ambient in [Town]: night under an open sky. About twice the
/// dungeon's and cool where the dungeon's is warm, so the fires and the lit
/// windows are the warm things in it; the moon adds the rest
/// ([`TOWN_SKY`]).
pub const TOWN_AMBIENT: Vec3 = Vec3::new(0.054, 0.063, 0.084);
/// The sky over [Town]: a fine night. ART.md's "Night" overhead, paling
/// to a grey-blue at the horizon (which distance fades into), a scatter
/// of stars and a moon over the lane to the south, ahead of whoever
/// arrives by the portal and a little to their right. The moon wears a
/// soft ring, and a little thin cloud drifts across, pale where it comes
/// near the moon and hardly seen elsewhere but by the stars it hides. Its
/// light is cool and dim: enough to tell a roof from the sky and to see
/// the far side of the square, never enough to dull a fire.
pub const TOWN_SKY: engine::Sky = engine::Sky {
    zenith: Vec3::new(0.0045, 0.0075, 0.018),
    horizon: Vec3::new(0.016, 0.022, 0.038),
    stars: 0.55,
    moon_dir: Vec3::new(-0.16, 0.47, 0.87),
    moon_color: Vec3::new(0.62, 0.64, 0.56),
    moon_radius: 0.024,
    moon_ring: 0.38,
    cloud: 0.30,
    cloud_drift: 0.0,
    light: Vec3::new(0.105, 0.128, 0.176),
};
/// The ambient on what the player holds in [Town], as a multiple of
/// [`TOWN_AMBIENT`], which is already enough to see by: less than in the
/// dungeon ([`ACTOR_FILL`]).
pub const TOWN_HELD_AMBIENT: f32 = 2.6;
/// How fast the cloud over [Town] drifts, in the sky's own units a second:
/// about the moon's own width in half a minute, so a streak takes some
/// minutes to pass it and is only seen to have moved.
pub const TOWN_CLOUD_DRIFT: f32 = 0.003;
/// Where the night air begins to take things in [Town], and where it has
/// taken them: far enough that the whole square is seen from the portal
/// and the roofs across it stand against the sky.
pub const TOWN_FOG_START: f32 = 8.0;
pub const TOWN_FOG_END: f32 = 48.0;
/// What distance fades into, and the colour behind everything: ART.md's
/// "Deep murk", #0e0d0b, a brown-black, in linear RGB.
pub const FOG_COLOR: Vec3 = Vec3::new(0.00439, 0.00402, 0.00335);
/// Distance at which the murk begins, and where it has swallowed everything.
/// Still a ramp, so the far end of a room fades rather than cuts off.
pub const FOG_START: f32 = 1.0;
pub const FOG_END: f32 = 14.0;
/// A light the player carries (see [`World::light`]): its colour, how
/// strong it is, where it fades to nothing, how far its flame wavers as a
/// share of its strength, and where it is held (see [`frame_params`]).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CarriedLight {
    pub color: Vec3,
    pub intensity: f32,
    pub radius: f32,
    pub flicker: f32,
    /// To the player's right (so less than nothing is to the left), ahead
    /// of them, and below the eyes.
    pub hold: Vec3,
}

/// A torch in the off hand: warm, but weaker and shorter than one on a
/// wall ([`crate::torches::TORCH_LIGHT`]), so torch-lit stretches of a
/// floor feel different from the rest. Its pool on the walls is a few
/// tiles across; past that the dark takes over. An open flame, held out
/// to the left: it wavers. The light hangs on the side and at the height
/// the flame is drawn at ([`crate::actors::HELD_TORCH_FLAME`]) but nearer
/// the player, inside their own girth, so that it never passes into a wall
/// they are pressed against.
pub const HAND_TORCH: CarriedLight = CarriedLight {
    color: Vec3::new(1.0, 0.6, 0.3),
    intensity: 1.35,
    radius: 4.6,
    flicker: 1.0,
    hold: Vec3::new(-0.2, 0.14, crate::actors::HELD_TORCH_FLAME.z),
};
/// A lantern at the belt: a bit more light than the torch and a bit
/// further, a shade paler behind its horn panes, and steady. Still weaker
/// than a torch on a wall.
pub const LANTERN: CarriedLight = CarriedLight {
    color: Vec3::new(1.0, 0.66, 0.36),
    intensity: 1.65,
    radius: 5.8,
    flicker: 0.3,
    hold: Vec3::new(0.18, 0.12, 0.30),
};

/// What each light the player may carry is like.
pub fn carried_light(source: items::LightSource) -> CarriedLight {
    match source {
        items::LightSource::Torch => HAND_TORCH,
        items::LightSource::Lantern => LANTERN,
    }
}
/// How the ambient, and a carried light if there is one, pick out
/// creatures and loot: a figure gets two and a half times the ambient, so
/// with no light carried it is still a dim shape against a darker wall.
/// A carried light reaches it with a slow falloff (at three tiles about
/// ten times what it gives the wall beside it, and still faintly at four).
/// What the player holds gets thirteen times the ambient, so that away from a
/// fire it is dim wood and dull steel in the hand and not a black shape
/// across the view; the room round it is no brighter for it.
pub const ACTOR_FILL: engine::ActorFill = engine::ActorFill {
    ambient: 2.5,
    light: 1.3,
    falloff: 0.02,
    held: 13.0,
};

/// The camera and lighting for the player's view at `time`. `brightness`
/// (0 to 1) scales all light and the fog, for fades: at 0 the frame is black.
/// `light` is the light the player carries, if they carry one; without one
/// the frame's own light is dark, and only the ambient and whatever the
/// scene adds (wall torches, bolts) light it.
pub fn frame_params(
    player: &Player,
    alpha: f32,
    time: f32,
    brightness: f32,
    light: Option<items::LightSource>,
) -> FrameParams {
    let p = player.interpolated_pos(alpha);
    let camera = Camera {
        position: Vec3::new(p.x, player.eyes, p.y),
        yaw: player.yaw,
        pitch: player.pitch,
        ..Default::default()
    };
    // With nothing carried the frame's light is black, held where a torch
    // would be and reaching as far.
    let lit = light.map(carried_light);
    let held = lit.unwrap_or(HAND_TORCH);
    let fwd = Vec2::new(player.yaw.sin(), -player.yaw.cos());
    let right = Vec2::new(player.yaw.cos(), player.yaw.sin());
    let hand = p + right * held.hold.x + fwd * held.hold.y;
    let waver = 0.05 * (time * 11.0).sin() + 0.035 * (time * 23.7 + 1.3).sin();
    let brightness = brightness.clamp(0.0, 1.0);
    let carried = lit.map_or(Vec3::ZERO, |l| {
        l.color * l.intensity * (1.0 + l.flicker * waver)
    });
    FrameParams {
        camera,
        lighting: Lighting {
            light_pos: Vec3::new(hand.x, player.eyes - held.hold.z, hand.y),
            light_radius: held.radius,
            light_color: carried * brightness,
            ambient: AMBIENT * brightness,
            fog_color: FOG_COLOR * brightness,
            fog_start: FOG_START,
            fog_end: FOG_END,
            actors: ACTOR_FILL,
            sky: None,
        },
    }
}

impl engine::Game for World {
    fn setup(&mut self, gpu: &Gpu, renderer: &mut Renderer) -> anyhow::Result<()> {
        self.upload(gpu, renderer);
        Ok(())
    }

    fn look(&mut self, mouse_delta: Vec2) {
        let k = MOUSE_SENSITIVITY * self.prefs.values.sensitivity;
        self.player.look(mouse_delta.x * k, -mouse_delta.y * k);
    }

    fn update(&mut self, input: &InputState, dt: f32) {
        self.tick(input, dt);
        // After the tick, which returns early in many places, so that
        // whatever it changed is told.
        self.tell_discord();
    }

    fn sync(&mut self, gpu: &Gpu, renderer: &mut Renderer) {
        self.sync_floor(gpu, renderer);
    }

    fn frame(&self, alpha: f32) -> FrameParams {
        self.frame_params(alpha)
    }

    fn takes_escape(&self) -> bool {
        // Escape closes the inventory, the character screen or the full map,
        // else opens or closes the pause screen, which frees the mouse and
        // has Quit.
        true
    }

    fn wants_cursor(&self) -> bool {
        self.inventory_open
            || self.character_open
            || self.pause.open
            || self.dealing.is_some()
            || self.bargain.is_some()
            || self.session.menu.is_some()
    }

    fn focus_lost(&mut self) {
        // A screen that has the cursor has stopped the dungeon already, and
        // nothing more can happen to the dead.
        if !self.wants_cursor() && !matches!(self.phase, Phase::Dead { .. }) {
            self.open_pause();
        }
    }

    fn frame_cap(&self) -> engine::FrameCap {
        self.prefs.values.fps
    }

    fn screen_lines(&self) -> Option<u32> {
        self.prefs.values.screen_lines
    }

    fn fullscreen(&self) -> bool {
        self.prefs.values.fullscreen
    }

    fn toggle_fullscreen(&mut self) {
        // The same setting as the row on the pause screen, which shows the
        // change if it is up, and written at once as a change there is.
        let on = !self.prefs.values.fullscreen;
        if self.prefs.values.set_fullscreen(on) {
            self.prefs.touch();
            self.prefs.save_if_changed();
        }
    }

    fn wants_quit(&self) -> bool {
        self.pause.quit
    }

    fn closing(&mut self) {
        // However the game ends, the run in progress is kept (spec 4.7).
        self.save_now();
        self.prefs.save_if_changed();
    }

    fn scene(&self, scene: &mut Scene, alpha: f32) {
        self.draw_scene(scene, alpha);
    }

    fn ui(&self, ui: &mut Ui, _alpha: f32) {
        self.draw_ui(ui);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tabs::Tab;

    const DT: f32 = 1.0 / 60.0;

    fn centre(tile: (u32, u32)) -> Vec2 {
        Vec2::new(tile.0 as f32 + 0.5, tile.1 as f32 + 0.5)
    }

    #[test]
    fn the_score_knows_the_title_from_the_town_and_the_dungeon() {
        use crate::sound::score::Place;
        let mut world = World::new(Run::new(1));
        assert_eq!(world.score_place(), Place::Dungeon);
        world.enter_town(1);
        assert_eq!(world.score_place(), Place::Town);
        world.open_front();
        assert_eq!(world.score_place(), Place::Title, "over the town");
    }

    #[test]
    fn the_fullscreen_keys_flip_the_setting_and_keep_it() {
        use engine::Game;
        let dir =
            std::env::temp_dir().join(format!("soulink-fullscreen-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let path = dir.join("settings.cfg");
        let mut world = World::new(Run::new(1));
        world.prefs = crate::settings::Prefs::at(path.clone());
        assert!(!world.fullscreen(), "a window until the player says");
        world.toggle_fullscreen();
        assert!(world.fullscreen());
        assert!(world.prefs.values.fullscreen, "it is the setting itself");
        assert!(!world.prefs.is_dirty(), "written at once");
        assert!(crate::settings::load(&path).fullscreen);
        world.toggle_fullscreen();
        assert!(!world.fullscreen());
        assert!(!crate::settings::load(&path).fullscreen);
        // The pause screen's row and the keys are one setting.
        world.prefs.values.set_fullscreen(true);
        assert!(world.fullscreen());
        world.toggle_fullscreen();
        assert!(!world.prefs.values.fullscreen);
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// Runs `ticks` ticks with `keys` held, the way the engine does: a key
    /// counts as newly pressed only on the first tick.
    fn run_ticks(world: &mut World, keys: &[KeyCode], ticks: u32) {
        let mut input = InputState::default();
        for &k in keys {
            input.key(k, true);
        }
        for _ in 0..ticks {
            world.tick(&input, DT);
            input.end_tick();
        }
    }

    #[test]
    fn a_blow_that_hurts_a_tollkeeper_spills_their_coin() {
        let mut world = World::new(Run::new(1));
        world.combat.enemies.clear();
        world.character.currency = 1000;
        let hit = |world: &mut World, damage| {
            world.thrown.push(Event::PlayerHit { damage });
            run_ticks(world, &[], 1);
            world.character.currency
        };
        assert_eq!(hit(&mut world, 5.0), 1000);
        assert!(world.give_relic(Relic::Tollkeeper));
        // Soaked whole, it hurt no one.
        assert_eq!(hit(&mut world, 0.0), 1000);
        assert_eq!(hit(&mut world, 5.0), 950);
        assert_eq!(world.coin_feed.change, -50);
        // Their blows are the weaker for it from the next tick.
        run_ticks(&mut world, &[], 1);
        assert_eq!(
            world.combat.fighter.toll,
            crate::purse::toll(&world.character)
        );
    }

    /// Runs `ticks` ticks clicking attack over and over: F down one tick, up
    /// the next.
    fn attack_ticks(world: &mut World, ticks: u32) {
        let mut input = InputState::default();
        for i in 0..ticks {
            input.key(KeyCode::KeyF, i % 2 == 0);
            world.tick(&input, DT);
            input.end_tick();
        }
    }

    /// A world with nothing hostile on the first floor, for tests about
    /// walking, doors and stairs. Floors reached later have their enemies.
    fn calm(seed: u64) -> World {
        calm_at(Run::new(seed))
    }

    fn calm_at(run: Run) -> World {
        let mut world = World::new(run);
        world.combat.enemies.clear();
        world
    }

    fn ticks_for(seconds: f32) -> u32 {
        (seconds / DT).ceil() as u32 + 1
    }

    #[test]
    fn keys_map_to_intent() {
        let mut input = InputState::default();
        assert_eq!(read_intent(&input), MoveIntent::default());
        input.key(KeyCode::KeyW, true);
        input.key(KeyCode::KeyA, true);
        input.key(KeyCode::ShiftLeft, true);
        assert_eq!(
            read_intent(&input),
            MoveIntent {
                forward: 1.0,
                strafe: -1.0,
                run: true
            }
        );
        input.key(KeyCode::KeyS, true);
        assert_eq!(read_intent(&input).forward, 0.0);
    }

    #[test]
    fn buttons_map_to_the_fighting_controls() {
        let ahead = Vec2::new(0.6, -0.8);
        let none = read_controls(&InputState::default(), Vec2::ZERO, false);
        assert_eq!(none, combat::Controls::default());

        // Attack: the left button or F, pressed this tick and held.
        let mut input = InputState::default();
        input.mouse_button(MouseButton::Left, true);
        let c = read_controls(&input, ahead, true);
        assert!(c.attack_pressed && c.attack_held && !c.guard && !c.dodge);
        assert_eq!((c.move_dir, c.sprint), (ahead, true));
        input.end_tick();
        let c = read_controls(&input, ahead, false);
        assert!(!c.attack_pressed && c.attack_held);
        // A click within one tick is pressed but not held.
        let mut input = InputState::default();
        input.mouse_button(MouseButton::Left, true);
        input.mouse_button(MouseButton::Left, false);
        let c = read_controls(&input, Vec2::ZERO, false);
        assert!(c.attack_pressed && !c.attack_held);
        let mut input = InputState::default();
        input.key(KeyCode::KeyF, true);
        assert!(read_controls(&input, Vec2::ZERO, false).attack_pressed);

        // Guard: the right button or Q, held.
        let presses: [fn(&mut InputState); 2] = [
            |i| i.mouse_button(MouseButton::Right, true),
            |i| i.key(KeyCode::KeyQ, true),
        ];
        for press in presses {
            let mut input = InputState::default();
            press(&mut input);
            input.end_tick();
            let c = read_controls(&input, Vec2::ZERO, false);
            assert!(c.guard && !c.attack_held && !c.dodge);
        }

        // Space dodges, on the press only, and no longer attacks.
        let mut input = InputState::default();
        input.key(KeyCode::Space, true);
        let c = read_controls(&input, Vec2::ZERO, false);
        assert!(c.dodge && !c.attack_pressed && !c.attack_held);
        input.end_tick();
        assert!(!read_controls(&input, Vec2::ZERO, false).dodge);
    }

    #[test]
    fn space_dodges_the_way_the_keys_point_and_the_camera_ducks() {
        // The player starts facing the longest open run from the entrance.
        let mut world = calm(1);
        let start = world.player.pos;
        let ahead = world.player.forward();
        let room = |p: Vec2| !crate::collision::overlaps_wall(&world.floor, p, 0.3);
        assert!((1..=4).all(|i| room(start + ahead * 0.5 * i as f32)));
        assert_eq!(camera_cue(&world.combat.fighter), (0.0, 0.0));
        run_ticks(&mut world, &[KeyCode::KeyW, DODGE_KEY], 1);
        assert!(world.events.contains(&Event::DodgeStarted));
        run_ticks(&mut world, &[KeyCode::KeyW], 6);
        let (dip, _) = camera_cue(&world.combat.fighter);
        assert!(dip > 0.02, "{dip}");
        let during = world.frame_params(1.0).camera.position.y;
        assert!(during < EYE_HEIGHT - 0.02);
        // The dodge itself is smeared between ticks like walking.
        assert!(world.player.prev_pos != world.player.pos);
        run_ticks(&mut world, &[], 20);
        let gone = (world.player.pos - start).dot(ahead);
        assert!(gone > combat::DODGE_DISTANCE * 0.95, "{gone}");
        assert_eq!(camera_cue(&world.combat.fighter), (0.0, 0.0));
        assert_eq!(world.frame_params(1.0).camera.position.y, EYE_HEIGHT);
    }

    #[test]
    fn the_view_holds_still_against_a_prop_and_never_jumps_back() {
        let mut world = calm(1);
        let ahead = world.player.forward();
        // Met head on, then off centre, so that they slide round it.
        for aside in [0.0, 0.1] {
            let start = world.player.pos;
            let side = world.player.right() * aside;
            world.combat.fixed = vec![(start + ahead * 0.8 + side, 0.3)];
            for tick in 0..60 {
                let shown = world.frame_params(1.0).camera.position;
                run_ticks(&mut world, &[KeyCode::KeyW], 1);
                let next = world.frame_params(0.0).camera.position;
                assert!(
                    shown.distance(next) < 1e-4,
                    "{aside} {tick}: {shown} {next}"
                );
            }
            let gone = world.player.pos.distance(start);
            if aside == 0.0 {
                assert!((0.2..0.25).contains(&gone), "{gone}");
                let still = world.player.pos.distance(world.player.prev_pos);
                assert!(still < 1e-3, "{still}");
            } else {
                assert!(gone > 0.25, "{gone}");
            }
            world.player.pos = start;
            world.player.prev_pos = start;
        }
    }

    #[test]
    fn sprinting_spends_stamina_and_guarding_slows_the_walk() {
        let mut world = calm(1);
        let full = world.combat.fighter.stamina;
        // Sprinting on the spot costs nothing: only running does.
        run_ticks(&mut world, &[KeyCode::ShiftLeft], 30);
        assert_eq!(world.combat.fighter.stamina, full);
        for dir in [KeyCode::KeyW, KeyCode::KeyS, KeyCode::KeyA, KeyCode::KeyD] {
            run_ticks(&mut world, &[dir, KeyCode::ShiftLeft], 10);
        }
        assert!(world.combat.fighter.stamina < full);

        // Guarding, a step goes half as far.
        let mut walk = calm(1);
        let mut guard = calm(1);
        run_ticks(&mut walk, &[KeyCode::KeyW], 1);
        run_ticks(&mut guard, &[KeyCode::KeyQ], 1);
        run_ticks(&mut guard, &[KeyCode::KeyW, KeyCode::KeyQ], 1);
        let stepped = |w: &World| w.player.pos.distance(w.player.prev_pos);
        assert!(stepped(&walk) > 0.0);
        let ratio = stepped(&guard) / stepped(&walk);
        assert!((ratio - combat::BRACED_PACE).abs() < 0.01, "{ratio}");
    }

    #[test]
    fn a_dodge_or_heavy_refused_for_want_of_stamina_marks_the_stamina_bar() {
        let mut world = calm(1);
        world.combat.fighter.stamina = 0.0;
        run_ticks(&mut world, &[DODGE_KEY], 1);
        assert!(world.events.contains(&Event::OutOfStamina));
        assert!(world.winded > 0.0);
        run_ticks(&mut world, &[], ticks_for(WINDED_TIME) + 1);
        assert_eq!(world.winded, 0.0);
    }

    #[test]
    fn camera_sits_at_eye_height_over_the_player() {
        let player = Player::new(Vec2::new(3.5, 4.5), 0.0);
        let f = frame_params(&player, 1.0, 0.0, 1.0, None);
        assert_eq!(f.camera.position, Vec3::new(3.5, EYE_HEIGHT, 4.5));
    }

    #[test]
    fn a_foot_lands_on_what_the_floor_is_laid_with() {
        use crate::{sound::Ground::*, strata::Stratum};
        for stratum in Stratum::ALL {
            let depth = (1..100).find(|&d| Stratum::at(d) == stratum).unwrap();
            let mut heard = Vec::new();
            for seed in 1..=6 {
                let floor = Run::at_depth(seed, depth).generate_floor();
                for room in &floor.rooms {
                    let at = centre(room.center());
                    heard.push(ground_at(&floor, false, seed, at));
                    assert_eq!(ground_at(&floor, true, seed, at), Cobbles);
                }
            }
            let most = [Stone, Boards, Grit, Cinder, Cobbles]
                .into_iter()
                .max_by_key(|g| heard.iter().filter(|h| *h == g).count());
            let laid = match stratum {
                Stratum::Cellars | Stratum::Crypt => Stone,
                Stratum::Caves => Grit,
                Stratum::BurningDeep => Cinder,
            };
            assert_eq!(most, Some(laid), "{stratum:?}: {heard:?}");
            // Rooms people lived in are boarded, wherever they are.
            assert!(heard.contains(&Boards), "{stratum:?}: {heard:?}");
        }
    }

    #[test]
    fn new_world_spawns_on_a_walkable_entrance_and_meshes() {
        let world = World::new(Run::new(1));
        assert!(world.tile_underfoot().is_walkable());
        assert_eq!(world.player.pos, centre(world.floor.entrance));
        assert!(!crate::collision::overlaps_wall(
            &world.floor,
            world.player.pos,
            crate::player::RADIUS
        ));
        assert!(!floor_mesh::build_with_soot(&world.floor, &[]).is_empty());
        assert!(world.mesh_dirty());
        assert_eq!(world.brightness(), 1.0);
    }

    #[test]
    fn use_key_away_from_anything_does_nothing() {
        let mut world = calm(1);
        // The entrance is the middle of a room; turn until no wall is in reach.
        let found = (0..8).any(|i| {
            world.player.yaw = i as f32 * std::f32::consts::FRAC_PI_4;
            interact::facing_tile(
                &world.floor,
                world.player.pos,
                world.player.forward(),
                interact::REACH,
            )
            .is_none()
        });
        assert!(found, "entrance has a wall in reach in every direction");
        let before = world.floor.clone();
        assert_eq!(world.use_key(), Used::Nothing);
        assert_eq!(world.floor, before);
        assert_eq!(world.phase, Phase::Playing);
    }

    #[test]
    fn stairs_take_the_player_down_a_floor() {
        for seed in [1, 2, 3, 42] {
            let mut world = calm(seed);
            let top = world.floor.clone();
            world.player = Player::new(centre(top.stairs), 0.0);
            world.player.pitch = 0.2;
            assert!(world.on_stairs());

            // Press E: the fade out starts and the player is held still.
            run_ticks(&mut world, &[USE_KEY], 1);
            run_ticks(&mut world, &[KeyCode::KeyW], 2);
            assert!(matches!(world.phase, Phase::Leaving { .. }));
            assert_eq!(world.run.depth, 1);
            assert_eq!(world.player.pos, centre(top.stairs));
            assert!(world.brightness() < 1.0);

            // Once the fade ends the next floor is in place.
            run_ticks(&mut world, &[], ticks_for(FADE_TIME));
            assert_eq!(world.run.depth, 2);
            assert_ne!(world.floor, top);
            assert_eq!(world.floor, Run::at_depth(seed, 2).generate_floor());
            assert_eq!(world.player.pos, centre(world.floor.entrance));
            assert_eq!(world.player.prev_pos, world.player.pos);
            assert_eq!(world.player.pitch, 0.2);
            assert!(world.mesh_dirty());

            // And the view fades back in to normal play.
            run_ticks(&mut world, &[], ticks_for(FADE_TIME));
            assert_eq!(world.phase, Phase::Playing);
            assert_eq!(world.brightness(), 1.0);
        }
    }

    #[test]
    fn a_flash_does_not_come_along_to_another_floor() {
        let mut world = calm(1);
        let flash = || actors::Flash::new(actors::FlashKind::Bolt, Vec2::ONE);
        world.flashes.push(flash());
        world.visit_town();
        assert!(world.flashes.is_empty(), "into town");
        world.flashes.push(flash());
        let parked = world.parked.take().expect("the floor is kept");
        world.come_back(parked);
        assert!(world.flashes.is_empty(), "back to the floor");
    }

    #[test]
    fn holding_the_use_key_descends_only_once() {
        let mut world = calm(5);
        world.player = Player::new(centre(world.floor.stairs), 0.0);
        run_ticks(&mut world, &[USE_KEY], ticks_for(FADE_TIME) * 6);
        assert_eq!(world.run.depth, 2);
        assert_eq!(world.phase, Phase::Playing);
    }

    #[test]
    fn several_floors_in_a_row() {
        let mut world = calm(11);
        for depth in 2..=7 {
            world.combat.enemies.clear();
            world.player = Player::new(centre(world.floor.stairs), 0.0);
            run_ticks(&mut world, &[USE_KEY], 1);
            run_ticks(&mut world, &[], ticks_for(FADE_TIME) * 2);
            assert_eq!(world.run.depth, depth);
            assert_eq!(world.phase, Phase::Playing);
            assert!(world.tile_underfoot().is_walkable());
        }
        assert_eq!((world.run.layer(), world.run.floor_in_layer()), (2, 2));
    }

    #[test]
    fn discord_is_told_of_each_floor_as_it_is_reached() {
        let mut world = calm(11);
        let update = |world: &mut World, keys: &[KeyCode], n: u32| {
            let mut input = InputState::default();
            for &k in keys {
                input.key(k, true);
            }
            for _ in 0..n {
                engine::Game::update(world, &input, DT);
                input.end_tick();
            }
        };
        update(&mut world, &[], 1);
        let shown = |world: &World| world.discord.shown().unwrap().details.clone();
        assert_eq!(shown(&world), "Layer 1: Floor 1/5");
        for floor in 2..=3 {
            world.combat.enemies.clear();
            world.player = Player::new(centre(world.floor.stairs), 0.0);
            update(&mut world, &[USE_KEY], 1);
            update(&mut world, &[], ticks_for(FADE_TIME) * 2);
            assert_eq!(world.run.depth, floor);
        }
        assert_eq!(shown(&world), "Layer 1: Floor 3/5");
        assert_eq!(
            world.discord.shown().unwrap().state,
            "Lv. 1 Human Barbarian"
        );
        assert!(!world.discord.is_live());
    }

    /// A walkable tile next to the secret door at `door`, on the side that
    /// can be reached from the entrance (the secret room's side cannot).
    fn approach(floor: &Floor, door: (u32, u32)) -> ((u32, u32), Vec2) {
        let reachable = reachable_from_entrance(floor);
        let (dx, dy) = (door.0 as i32, door.1 as i32);
        for (ox, oy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
            let (nx, ny) = (dx + ox, dy + oy);
            if nx >= 0 && ny >= 0 && reachable.contains(&(nx as u32, ny as u32)) {
                // Facing back towards the door.
                return ((nx as u32, ny as u32), Vec2::new(-ox as f32, -oy as f32));
            }
        }
        panic!("secret door at {door:?} has no reachable neighbour");
    }

    fn reachable_from_entrance(floor: &Floor) -> std::collections::HashSet<(u32, u32)> {
        let mut seen = std::collections::HashSet::from([floor.entrance]);
        let mut queue = vec![floor.entrance];
        while let Some((x, y)) = queue.pop() {
            for (ox, oy) in [(1i32, 0i32), (-1, 0), (0, 1), (0, -1)] {
                let (nx, ny) = (x as i32 + ox, y as i32 + oy);
                if floor.tile(nx, ny).is_walkable() && seen.insert((nx as u32, ny as u32)) {
                    queue.push((nx as u32, ny as u32));
                }
            }
        }
        seen
    }

    fn yaw_of(dir: Vec2) -> f32 {
        // forward() is (sin yaw, -cos yaw).
        dir.x.atan2(-dir.y)
    }

    #[test]
    fn searching_the_right_wall_opens_a_secret_door() {
        let mut checked = 0;
        for seed in 1..=20 {
            let mut world = calm(seed);
            let Some(&door) = world.floor.secret_doors().first() else {
                continue;
            };
            checked += 1;
            let (stand, dir) = approach(&world.floor, door);
            let room_before = reachable_from_entrance(&world.floor).len();

            // Facing away from it finds nothing.
            world.player = Player::new(centre(stand), yaw_of(-dir));
            world.upload_done_for_test();
            let before = world.floor.clone();
            if interact::facing_tile(
                &world.floor,
                world.player.pos,
                world.player.forward(),
                interact::REACH,
            )
            .is_none_or(|t| world.floor.tile(t.0, t.1) != Tile::SecretDoor)
            {
                assert_eq!(world.use_key(), Used::Nothing);
                assert_eq!(world.floor, before);
                assert!(!world.mesh_dirty());
            }

            // Facing it, the use key reveals it.
            world.player.yaw = yaw_of(dir);
            // The wall blocks the way until then.
            run_ticks(&mut world, &[KeyCode::KeyW], 90);
            assert!(
                world.player.pos.distance(centre(door)) > 0.5,
                "walked into an unfound secret door"
            );
            world.player = Player::new(centre(stand), yaw_of(dir));
            run_ticks(&mut world, &[USE_KEY], 1);
            assert_eq!(world.floor.tile(door.0 as i32, door.1 as i32), Tile::Door);
            assert!(world.mesh_dirty());

            // Now the player can walk through into the secret room.
            run_ticks(&mut world, &[KeyCode::KeyW], 120);
            assert!(
                world.player.pos.distance(centre(stand)) > 0.9,
                "could not walk through the revealed door (seed {seed})"
            );
            assert!(reachable_from_entrance(&world.floor).len() > room_before);
        }
        assert!(checked >= 10, "only {checked} floors had a secret door");
    }

    /// The secret door of the room `(x, y)` is in: the one that shuts it
    /// in, which may be down a passage from it.
    fn door_of_secret_room(floor: &Floor, x: u32, y: u32) -> (u32, u32) {
        floor
            .secret_door_into(x, y)
            .expect("a secret room has its door")
    }

    #[test]
    fn an_elite_sealed_in_a_secret_room_waits_for_its_door_to_be_found() {
        let (mut sealed, mut came) = (0, 0);
        for seed in 1..=60 {
            let mut world = World::new(Run::new(seed));
            // Only what the secret rooms hold.
            let floor = world.floor.clone();
            world.combat.enemies.retain(|e| {
                floor
                    .room_at(e.pos.x as u32, e.pos.y as u32)
                    .is_some_and(|r| r.secret)
            });
            assert!(world.combat.enemies.iter().all(|e| e.elite), "seed {seed}");
            let Some(start) = world.combat.enemies.first().map(|e| e.pos) else {
                continue;
            };
            world.combat.enemies.truncate(1);
            sealed += 1;
            // Seen as far off as anyone is.
            assert!(world.give_light(items::LightSource::Lantern));
            world.combat.fighter.max_health = 1.0e9;
            world.combat.fighter.health = 1.0e9;

            // Stood right outside its door, it neither sees nor hears.
            let door = door_of_secret_room(&floor, start.x as u32, start.y as u32);
            let (stand, dir) = approach(&floor, door);
            world.player = Player::new(centre(stand), yaw_of(dir));
            run_ticks(&mut world, &[], ticks_for(3.0));
            let elite = &world.combat.enemies[0];
            assert_eq!(elite.mind, combat::Mind::Idle, "seed {seed}");
            assert_eq!(elite.pos, start, "seed {seed}");

            // The door found, the one who found it stands where they are.
            run_ticks(&mut world, &[USE_KEY], 1);
            assert_eq!(world.floor.tile(door.0 as i32, door.1 as i32), Tile::Door);
            let in_view = combat::line_of_sight(&world.floor, start, world.player.pos);
            run_ticks(&mut world, &[], ticks_for(8.0));
            let elite = &world.combat.enemies[0];
            if in_view {
                // It saw them through the doorway, and it came: round its
                // chests if it had to, with the player not having stirred.
                // (One with a bow or a staff has them in range from where
                // it stands, and looses from there.)
                came += 1;
                assert_ne!(elite.mind, combat::Mind::Idle, "seed {seed}");
                let near = elite.volley().map_or(2.5, |v| v.range);
                assert!(
                    elite.pos.distance(world.player.pos) < near,
                    "seed {seed}: the elite stopped at {:?}, the player at {:?}",
                    elite.pos,
                    world.player.pos
                );
            } else {
                // Out of sight of the doorway it is still waiting inside.
                assert_eq!(elite.mind, combat::Mind::Idle, "seed {seed}");
            }
        }
        assert!(sealed >= 8, "only {sealed} floors had an elite sealed in");
        assert!(came >= 4, "only {came} of {sealed} saw the door open");
    }

    #[test]
    fn hud_shows_the_floor_and_prompts_on_the_stairs() {
        let mut world = calm_at(Run::at_depth(3, 7));
        assert_eq!(world.floor_label(), "Layer 2  Floor 2/5");
        assert_eq!(
            world.floor_kind_label(),
            Some("Something strong lurks here")
        );
        assert_eq!(
            World::new(Run::new(3)).floor_kind_label(),
            Some("The Cellars"),
            "an ordinary floor goes by its stratum"
        );
        assert!(World::new(Run::at_depth(3, 5)).floor_kind_label().is_some());

        // The banner is up on arrival and gone a few seconds later.
        assert_eq!(world.banner_alpha(), 1.0);
        let mut ui = Ui::new(1280, 720);
        world.draw_ui(&mut ui);
        let with_banner = ui.quad_count();
        run_ticks(&mut world, &[], ticks_for(BANNER_TIME));
        assert_eq!(world.banner_alpha(), 0.0);
        ui.reset(1280, 720);
        world.draw_ui(&mut ui);
        let plain = ui.quad_count();
        assert!(plain > 0 && plain < with_banner);

        // No prompt in the open; one on the stairs; none while fading out.
        assert_eq!(world.prompt(), None);
        world.player = Player::new(centre(world.floor.stairs), 0.0);
        assert_eq!(world.prompt().as_deref(), Some("E  Descend"));
        ui.reset(1280, 720);
        world.draw_ui(&mut ui);
        let prompted = ui.quad_count();
        // The same view without the prompt: there is none while arriving.
        world.phase = Phase::Arriving { t: 0.0 };
        ui.reset(1280, 720);
        world.draw_ui(&mut ui);
        assert!(prompted > ui.quad_count());
        world.phase = Phase::Playing;
        run_ticks(&mut world, &[USE_KEY], 1);
        assert_eq!(world.prompt(), None);
        assert_eq!(world.banner_alpha(), 0.0);

        // The new floor announces itself again.
        run_ticks(&mut world, &[], ticks_for(FADE_TIME));
        assert_eq!(world.floor_label(), "Layer 2  Floor 3/5");
        assert!(world.banner_alpha() > 0.9);
    }

    #[test]
    fn floors_come_with_their_enemies_and_the_stairs_heal_nothing() {
        let mut world = World::new(Run::new(4));
        assert!(!world.combat.enemies.is_empty());
        let first_floor = world.combat.enemies.clone();
        world.combat.enemies.clear();
        world.combat.fighter.health = 40.0;
        // Something left lying by the entrance stays behind on this floor.
        let entrance = centre(world.floor.entrance);
        let charm = trinket(&mut world.ids);
        world.lay(entrance, Vec2::Y, vec![charm]);
        assert_eq!(world.ground.items().len(), 1);
        world.player = Player::new(centre(world.floor.stairs), 0.0);
        run_ticks(&mut world, &[USE_KEY], 1);
        run_ticks(&mut world, &[], ticks_for(FADE_TIME));
        assert_eq!(world.run.depth, 2);
        // The next floor has its own enemies and a bare floor, and the
        // descent restores nothing: healing is the potions' job. All that
        // comes back is the trickle the seconds on the stairs were worth.
        assert!(!world.combat.enemies.is_empty());
        assert_ne!(world.combat.enemies, first_floor);
        assert!(world.ground.items().is_empty());
        let health = world.combat.fighter.health;
        assert!((40.0..40.0 + 2.0 * FADE_TIME).contains(&health), "{health}");
    }

    #[test]
    fn the_boss_seals_the_way_down() {
        let mut world = World::new(Run::at_depth(6, 5));
        assert!(world.combat.boss_alive());
        // Keep the test about the seal, not the fight.
        world
            .combat
            .enemies
            .retain(|e| e.kind == crate::combat::EnemyKind::Lord);
        world.combat.enemies[0].pos = centre(world.floor.entrance);
        world.player = Player::new(centre(world.floor.stairs), 0.0);
        assert_eq!(world.prompt().as_deref(), Some("The way down is sealed"));
        assert_eq!(world.use_key(), Used::Sealed);
        assert_eq!(world.phase, Phase::Playing);

        // With the boss dead the stairs work again.
        world.combat.enemies.clear();
        assert_eq!(world.prompt().as_deref(), Some("E  Descend"));
        assert_eq!(world.use_key(), Used::Stairs);
    }

    #[test]
    fn dying_ends_the_run_and_a_new_one_starts_in_town() {
        let mut world = World::new(Run::at_depth(8, 3));
        world.kills = 4;
        // Stand everything hostile on top of a nearly dead player.
        world.combat.fighter.health = 1.0;
        let here = world.player.pos;
        for (i, e) in world.combat.enemies.iter_mut().enumerate() {
            e.pos = here + Vec2::new(0.6 + 0.01 * i as f32, 0.0);
            e.mind = crate::combat::Mind::Chasing;
        }
        let mut input = InputState::default();
        let mut ticks = 0;
        while !matches!(world.phase, Phase::Dead { .. }) {
            world.tick(&input, DT);
            input.end_tick();
            ticks += 1;
            assert!(ticks < 600, "the player never died");
        }
        assert!(world.combat.fighter.is_dead());
        assert!(world.events.contains(&Event::PlayerDied));
        assert_eq!(world.prompt(), None);
        assert_eq!(world.banner_alpha(), 0.0);
        let died_at = world.player.pos;

        // The dead do not walk, and the restart key waits out the pause.
        run_ticks(&mut world, &[KeyCode::KeyW, KeyCode::Enter], 5);
        assert_eq!(world.player.pos, died_at);
        assert!(matches!(world.phase, Phase::Dead { .. }));
        assert_eq!(world.run.depth, 3);
        assert!(world.brightness() < 1.0);
        let mut ui = Ui::new(1280, 720);
        world.draw_ui(&mut ui);
        assert!(!ui.is_empty());

        // After the pause, Enter leads to the race screen and from there to
        // the class screen, with the race and the class of the fallen
        // picked, and Enter there begins a fresh run: in
        // town, full health, a different dungeon ahead, nothing carried
        // over but a share of the coin (and there was none).
        run_ticks(&mut world, &[], ticks_for(DEATH_PAUSE));
        run_ticks(&mut world, &[KeyCode::Enter], 1);
        assert_eq!(world.session.menu, Some(crate::menu::Menu::Races));
        assert!(world.town.is_some(), "the town stands behind it");
        let mut ui = Ui::new(1280, 720);
        world.draw_ui(&mut ui);
        assert!(!ui.is_empty());
        run_ticks(&mut world, &[KeyCode::Enter], 1);
        run_ticks(&mut world, &[KeyCode::Enter], 1);
        assert_eq!(world.session.menu, None);
        assert_eq!(world.character.class, items::Class::Barbarian);
        assert_eq!(world.phase, Phase::Playing);
        assert!(world.town.is_some());
        assert_eq!(world.run.depth, 1);
        assert_ne!(world.run.seed, 8);
        assert_eq!(world.kills, 0);
        assert_eq!(world.character.currency, 0);
        assert_eq!(world.character.level, 1);
        assert_eq!(world.combat.fighter.health, world.combat.fighter.max_health);
        assert!(world.mesh_dirty());
        // Through the portal is the top of that dungeon.
        world.leave_town();
        assert_eq!(world.run.depth, 1);
        assert_eq!(world.player.pos, centre(world.floor.entrance));
        assert_eq!(world.floor, Run::new(world.run.seed).generate_floor());
    }

    #[test]
    fn kills_are_counted() {
        let mut world = World::new(Run::new(2));
        world.combat.enemies.truncate(1);
        let here = world.player.pos;
        world.player.yaw = 0.0;
        world.combat.enemies[0].pos = here + Vec2::new(0.0, -0.8);
        world.combat.enemies[0].health = 1.0;
        attack_ticks(&mut world, 30);
        assert_eq!(world.kills, 1);
    }

    // ----- loot in the world ------------------------------------------------

    #[test]
    fn looting_everything_empties_the_floor_onto_the_ground() {
        // A boss floor: the boss's loot is sure to be among it.
        let mut world = World::new(Run::at_depth(4, 5));
        let enemies = world.combat.enemies.len();
        let chests = world.combat.chests.len();
        assert!(enemies > 0 && chests > 0);
        world.loot_everything();
        assert!(world.combat.enemies.is_empty());
        assert!(!world.combat.boss_alive());
        assert_eq!(world.kills, enemies as u32);
        assert!(world.events.is_empty());
        assert!(world.combat.chests.iter().all(|c| c.open_amount() == 1.0));
        // Every chest and the boss paid out at least one thing each.
        assert!(world.ground.items().len() > chests);
        assert_on_open_ground(&world);
    }

    fn trinket(ids: &mut ItemIds) -> Item {
        Item {
            id: ids.next(),
            name: "Bone Charm".to_string(),
            rarity: items::Rarity::Common,
            kind: items::ItemKind::Trinket,
            bonuses: items::Attributes::ZERO,
            item_level: 1,
            enchants: Vec::new(),
            modifiers: Vec::new(),
        }
    }

    fn potion(ids: &mut ItemIds) -> Item {
        Item {
            name: "Health Potion".to_string(),
            kind: items::ItemKind::Consumable(items::Consumable::HealthPotion(ids.peek())),
            ..trinket(ids)
        }
    }

    /// The item as rolled, whatever id it was handed.
    fn without_id(item: &Item) -> Item {
        Item {
            id: ItemId(0),
            ..item.clone()
        }
    }

    /// Everything on the floor lies on open ground: not in or against a
    /// wall, not in a chest or a standing prop.
    fn assert_on_open_ground(world: &World) {
        for lying in world.ground.items() {
            let p = lying.pos;
            assert!(
                world
                    .floor
                    .tile(p.x.floor() as i32, p.y.floor() as i32)
                    .is_walkable(),
                "{} landed in a wall at {p}",
                lying.item.name
            );
            assert!(
                !crate::collision::overlaps_wall(&world.floor, p, ground::CLEARANCE),
                "{} landed against a wall at {p}",
                lying.item.name
            );
            for (solid, radius) in world.combat.solids() {
                assert!(
                    solid.distance(p) >= radius + ground::CLEARANCE - 1e-4,
                    "{} landed in what stands at {solid}",
                    lying.item.name,
                );
            }
        }
    }

    /// Empties the belt, so pickups have somewhere to go.
    fn clear_belt(world: &mut World) {
        for i in 0..items::BELT_SIZE {
            world.character.inventory.clear(items::Place::Belt(i));
        }
    }

    /// Lays `item` right in front of the player, inside their reach.
    fn put_in_front(world: &mut World, item: Item) {
        let pos = world.player.pos + world.player.forward() * 0.3;
        world.ground.put(GroundItem { item, pos });
    }

    /// A shut chest outside any secret room with an open tile beside it that
    /// can be walked to from the entrance: the chest's index, and where to
    /// stand facing it.
    fn chest_to_open(world: &World) -> Option<(usize, Player)> {
        let reachable = reachable_from_entrance(&world.floor);
        let chest_tiles: Vec<_> = world.combat.chests.iter().map(|c| c.tile).collect();
        for (i, chest) in world.combat.chests.iter().enumerate() {
            if world.chest_is_secret(chest.tile) {
                continue;
            }
            for (ox, oy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                let n = (chest.tile.0 + ox, chest.tile.1 + oy);
                if n.0 < 0 || n.1 < 0 || chest_tiles.contains(&n) {
                    continue;
                }
                let n = (n.0 as u32, n.1 as u32);
                if reachable.contains(&n) {
                    let dir = Vec2::new(-ox as f32, -oy as f32);
                    return Some((i, Player::new(centre(n), yaw_of(dir))));
                }
            }
        }
        None
    }

    #[test]
    fn a_chest_opens_once_animates_stays_solid_and_spills_within_reach() {
        let mut checked = 0;
        for seed in 1..=40 {
            let mut world = calm(seed);
            let Some((_, stand)) = chest_to_open(&world) else {
                continue;
            };
            checked += 1;
            world.player = stand;
            assert_eq!(world.prompt().as_deref(), Some("E  Open chest"));
            run_ticks(&mut world, &[USE_KEY], 1);
            let i = world
                .combat
                .chests
                .iter()
                .position(|c| c.is_open())
                .expect("the use key opened no chest");
            assert_eq!(
                world.combat.chests.iter().filter(|c| c.is_open()).count(),
                1
            );
            assert!(world.combat.chests[i].open_amount() < 0.1);

            // It spilled at least one thing, on open ground the player can walk to.
            let spilled = world.ground.items().len();
            assert!(spilled >= 1, "seed {seed}: the chest was empty");
            assert!(spilled <= loot::MAX_DROP);
            assert_on_open_ground(&world);
            let reachable = reachable_from_entrance(&world.floor);
            for lying in world.ground.items() {
                let tile = (lying.pos.x.floor() as u32, lying.pos.y.floor() as u32);
                assert!(reachable.contains(&tile), "seed {seed}: out of reach");
            }
            // The nearest of it is right there to take.
            assert!(world.item_in_reach().is_some(), "seed {seed}");
            assert!(world.prompt().is_some_and(|p| p.starts_with("E  Take ")));

            // The lid swings back over a moment, and the chest opens only once.
            run_ticks(&mut world, &[], ticks_for(combat::CHEST_OPEN_TIME));
            assert_eq!(world.combat.chests[i].open_amount(), 1.0);
            assert_eq!(world.open_chest(i), Used::Nothing);
            assert_eq!(world.ground.items().len(), spilled);
            world.ground.clear();
            assert_eq!(world.chest_in_reach(), None);
            assert_ne!(world.prompt().as_deref(), Some("E  Open chest"));
            assert!(!matches!(world.use_key(), Used::OpenedChest(_)));

            // Open, it is still solid.
            let chest = world.combat.chests[i].pos;
            run_ticks(&mut world, &[KeyCode::KeyW], 60);
            assert!(
                world.player.pos.distance(chest)
                    >= combat::CHEST_RADIUS + crate::player::RADIUS - 1e-3,
                "seed {seed}: walked into an open chest"
            );
        }
        assert!(checked >= 5, "only {checked} floors had a chest to open");
    }

    #[test]
    fn a_secret_room_chest_is_rolled_as_secret() {
        let (mut secret, mut plain) = (0, 0);
        for seed in 1..=20 {
            let mut world = calm(seed);
            for i in 0..world.combat.chests.len() {
                let chest = world.combat.chests[i].clone();
                let room = world
                    .floor
                    .room_at(chest.tile.0 as u32, chest.tile.1 as u32)
                    .expect("chests stand in rooms");
                let is_secret = world.chest_is_secret(chest.tile);
                assert_eq!(is_secret, room.secret);
                if is_secret {
                    secret += 1;
                } else {
                    plain += 1;
                }
                // What spills is what that kind of chest rolls from its seed.
                world.ground.clear();
                assert_eq!(world.open_chest(i), Used::OpenedChest(i));
                let expected = loot::roll(
                    loot::Source::Chest { secret: is_secret },
                    world.run.depth,
                    crate::classes::Wearer::of(&world.character),
                    &mut world.loot_rng(chest.loot_seed),
                    &mut ItemIds::new(),
                );
                let got: Vec<Item> = world
                    .ground
                    .items()
                    .iter()
                    .map(|g| without_id(&g.item))
                    .collect();
                let expected: Vec<Item> = expected.iter().map(without_id).collect();
                assert_eq!(got, expected);
            }
        }
        assert!(secret > 0 && plain > 0, "{secret} secret, {plain} plain");
    }

    #[test]
    fn killing_a_boss_leaves_loot_where_it_fell() {
        let mut world = World::new(Run::new(2));
        world.combat.enemies.truncate(1);
        let here = world.player.pos;
        world.player.yaw = 0.0;
        let at = here + Vec2::new(0.0, -0.9);
        let seed = world.combat.enemies[0].loot_seed;
        world.combat.enemies[0] = combat::Enemy {
            health: 1.0,
            loot_seed: seed,
            ..combat::Enemy::new(combat::EnemyKind::Lord, false, 1, at)
        };
        let mut input = InputState::default();
        let mut died_at = None;
        for i in 0..60 {
            input.key(KeyCode::KeyF, i % 2 == 0);
            world.tick(&input, DT);
            input.end_tick();
            if let Some(Event::EnemyDied { pos, .. }) = world
                .events
                .iter()
                .find(|e| matches!(e, Event::EnemyDied { .. }))
            {
                died_at = Some(*pos);
                // Dropped at the killing blow, not when the body is gone.
                assert!(!world.combat.enemies.is_empty());
                assert!(!world.ground.items().is_empty());
                break;
            }
        }
        let died_at = died_at.expect("the boss never died");
        assert_on_open_ground(&world);
        for lying in world.ground.items() {
            assert!(lying.pos.distance(died_at) < 2.0);
        }
        // Dying wipes the floor clean along with everything else.
        world.restart();
        assert!(world.ground.items().is_empty());
    }

    #[test]
    fn drops_are_the_same_whatever_the_order_of_kills() {
        // A sub-boss floor, so something is sure to drop.
        let run = Run::at_depth(9, 2);
        let kill_all = |order: &[usize]| {
            let mut world = World::new(run);
            let enemies = world.combat.enemies.clone();
            let mut by_enemy = std::collections::HashMap::new();
            for &i in order {
                let e = &enemies[i];
                let before = world.ground.items().len();
                world.events = vec![Event::EnemyDied {
                    kind: e.kind,
                    elite: e.elite,
                    pos: e.pos,
                    loot_seed: e.loot_seed,
                }];
                world.drop_enemy_loot();
                let dropped: Vec<Item> = world.ground.items()[before..]
                    .iter()
                    .map(|g| without_id(&g.item))
                    .collect();
                by_enemy.insert(i, dropped);
            }
            assert_on_open_ground(&world);
            (by_enemy, world.ground)
        };
        let n = World::new(run).combat.enemies.len();
        let forward: Vec<usize> = (0..n).collect();
        let backward: Vec<usize> = (0..n).rev().collect();
        let (a, ground_a) = kill_all(&forward);
        let (b, _) = kill_all(&backward);
        assert_eq!(a, b);
        assert!(a.values().any(|items| !items.is_empty()));
        // And the same again, exactly, for the same seed and order.
        let (c, ground_c) = kill_all(&forward);
        assert_eq!(a, c);
        assert_eq!(ground_a, ground_c);
    }

    #[test]
    fn nothing_lands_inside_a_wall_or_a_chest() {
        for seed in 1..=8 {
            let mut world = calm_at(Run::at_depth(seed, 1 + seed as u32 % 5));
            let mut places: Vec<Vec2> = World::new(world.run)
                .combat
                .enemies
                .iter()
                .map(|e| e.pos)
                .collect();
            // Right on top of each chest, and pressed into the corners of rooms.
            places.extend(world.combat.chests.iter().map(|c| c.pos));
            places.extend(
                world
                    .floor
                    .rooms
                    .iter()
                    .map(|r| Vec2::new(r.x as f32 + 0.05, r.y as f32 + 0.05)),
            );
            places.truncate(30);
            for (k, &at) in places.iter().enumerate() {
                let items = (0..loot::MAX_DROP)
                    .map(|_| trinket(&mut world.ids))
                    .collect();
                let toward = Vec2::new((k as f32).cos(), (k as f32).sin());
                let landed = world.lay(at, toward, items);
                assert_eq!(landed.len(), loot::MAX_DROP);
            }
            assert_eq!(world.ground.items().len(), places.len() * loot::MAX_DROP);
            assert_on_open_ground(&world);
        }
    }

    #[test]
    fn an_altar_is_used_from_before_it_until_it_is_spent() {
        let mut stood = 0;
        for seed in 1..=24 {
            let mut world = calm_at(Run::at_depth(seed, 3));
            world.ground.clear();
            let Some(altar) = world.combat.altars.first().copied() else {
                assert_eq!(world.altar_in_reach(), None);
                continue;
            };
            stood += 1;
            let (s, c) = altar.yaw.sin_cos();
            let facing = Vec2::new(s, -c);
            let toward = (-facing.x).atan2(facing.y);
            world.player = world.player.moved_to(altar.pos + facing, toward);
            assert_eq!(world.altar_in_reach(), Some(0), "seed {seed}");
            assert_eq!(world.prompt().as_deref(), Some("E  Altar"));
            assert_eq!(world.use_key(), Used::Altar(0));
            // What lies before it comes first.
            clear_belt(&mut world);
            let thing = potion(&mut world.ids);
            put_in_front(&mut world, thing);
            assert_eq!(world.prompt().as_deref(), Some("E  Take Health Potion"));
            assert!(matches!(world.use_key(), Used::Took(_)));
            world.combat.altars[0].spent = true;
            assert_eq!(world.prompt().as_deref(), Some("The altar is spent"));
            assert_eq!(world.use_key(), Used::Nothing);
            // Not with a back turned to it, nor from across the room.
            world.player = world.player.moved_to(altar.pos + facing, altar.yaw);
            assert_eq!(world.altar_in_reach(), None);
            assert_eq!(world.prompt(), None);
            world.player = world.player.moved_to(altar.pos + facing * 1.8, toward);
            assert_eq!(world.altar_in_reach(), None);
        }
        assert!(stood > 5, "{stood}");
    }

    #[test]
    fn an_altar_can_be_stood_before_the_player_where_there_is_none() {
        let mut stood = 0;
        for seed in 1..=12 {
            let mut world = calm_at(Run::at_depth(seed, 1));
            let before = world.combat.altars.len();
            assert_eq!(before, 0, "none on the first floor");
            if !world.stand_altar() {
                assert!(world.combat.altars.is_empty());
                continue;
            }
            stood += 1;
            assert_eq!(world.altar_in_reach(), Some(0), "seed {seed}");
            let altar = world.combat.altars[0];
            let to_player = (world.player.pos - altar.pos).normalize();
            let (s, c) = altar.yaw.sin_cos();
            assert!(to_player.dot(Vec2::new(s, -c)) > 0.999, "it faces them");
            // One is enough.
            assert!(world.stand_altar());
            assert_eq!(world.combat.altars, [altar]);
        }
        assert!(stood > 6, "{stood}");
        let mut world = calm_at(Run::at_depth(1, 1));
        world.enter_town(2);
        assert!(!world.stand_altar(), "nor in the town");
    }

    #[test]
    fn the_use_key_takes_then_opens_then_descends_and_prompts_to_match() {
        let mut world = calm(3);
        clear_belt(&mut world);
        let stairs = world.floor.stairs;
        // A chest beside the stairs, the player on the stairs facing it.
        let (ox, oy) = [(1, 0), (-1, 0), (0, 1), (0, -1)]
            .into_iter()
            .find(|&(ox, oy)| {
                world
                    .floor
                    .tile(stairs.0 as i32 + ox, stairs.1 as i32 + oy)
                    .is_walkable()
            })
            .expect("the stairs have an open side");
        let tile = (stairs.0 as i32 + ox, stairs.1 as i32 + oy);
        world.combat.chests.push(combat::Chest::new(tile, 77));
        let chest = world.combat.chests.len() - 1;
        world.player = Player::new(centre(stairs), yaw_of(Vec2::new(ox as f32, oy as f32)));
        // And something lying at the player's feet, between them and the chest.
        let charm = trinket(&mut world.ids);
        let charm_id = charm.id;
        put_in_front(&mut world, charm);

        // First the item...
        assert_eq!(world.prompt().as_deref(), Some("E  Take Bone Charm"));
        assert_eq!(world.use_key(), Used::Took(charm_id));
        assert_eq!(world.notice(), Some("Took Bone Charm"));
        assert!(world.ground.items().is_empty());
        // ...then the chest...
        assert_eq!(world.prompt().as_deref(), Some("E  Open chest"));
        assert_eq!(world.use_key(), Used::OpenedChest(chest));
        // ...then what it held, one at a time...
        while !world.ground.items().is_empty() {
            let prompt = world.prompt().expect("no prompt for the spilled loot");
            if world.item_in_reach().is_none() {
                // Out of reach from the stairs: sweep it away for this test.
                world.ground.clear();
                break;
            }
            assert!(prompt.starts_with("E  Take "), "{prompt}");
            assert!(matches!(world.use_key(), Used::Took(_)));
        }
        // ...then the stairs.
        assert_eq!(world.prompt().as_deref(), Some("E  Descend"));
        assert_eq!(world.use_key(), Used::Stairs);
    }

    #[test]
    fn a_mimic_is_a_shut_chest_to_everything_until_it_is_reached_into() {
        let mut world = calm(3);
        world.combat.chests.clear();
        world.combat.props.clear();
        world.ground.clear();
        clear_belt(&mut world);
        let me = world.player.pos;
        let ahead = world.player.forward();
        let mut mimic = combat::Enemy::new(combat::EnemyKind::Mimic, false, 1, me + 1.4 * ahead);
        mimic.loot_seed = 5;
        world.combat.enemies = vec![mimic];
        let tile = combat::tile_of(world.combat.enemies[0].pos);
        let focus = |w: &World| {
            hud::focused_enemy(&w.combat.enemies, &w.floor, w.player.pos, ahead).is_some()
        };
        assert_eq!(world.prompt().as_deref(), Some("E  Open chest"));
        assert_eq!(world.map_view().mimics, [tile]);
        assert!(!focus(&world));
        // Even the rest it would not let them have says nothing.
        assert_eq!(world.rest_refused(crate::rest::Kind::Short), None);
        assert_eq!(world.use_key(), Used::Sprung);
        assert!(!world.combat.enemies[0].disguised() && focus(&world));
        assert!(world.map_view().mimics.is_empty());
        assert!(world.rest_refused(crate::rest::Kind::Short).is_some());
        assert_ne!(world.prompt().as_deref(), Some("E  Open chest"));
        // It has the bite it lay in wait with, and is heard to wake.
        world.tick(&InputState::default(), DT);
        assert!(world.combat.enemies[0].windup_progress().is_some());
    }

    #[test]
    fn an_item_in_reach_comes_before_searching_a_wall() {
        let mut checked = 0;
        for seed in 1..=10 {
            let mut world = calm(seed);
            let Some(&door) = world.floor.secret_doors().first() else {
                continue;
            };
            checked += 1;
            let (stand, dir) = approach(&world.floor, door);
            world.player = Player::new(centre(stand), yaw_of(dir));
            // Secret doors never prompt.
            if world.item_in_reach().is_none() && world.chest_in_reach().is_none() {
                assert_eq!(world.prompt(), None);
            }
            world.ground.clear();
            let charm = trinket(&mut world.ids);
            let id = charm.id;
            put_in_front(&mut world, charm);
            assert_eq!(world.prompt().as_deref(), Some("E  Take Bone Charm"));
            assert_eq!(world.use_key(), Used::Took(id));
            assert_eq!(
                world.floor.tile(door.0 as i32, door.1 as i32),
                Tile::SecretDoor
            );
            if world.chest_in_reach().is_none() {
                assert_eq!(world.use_key(), Used::SecretDoor(door.0, door.1));
            }
        }
        assert!(checked >= 5);
    }

    #[test]
    fn pickups_go_to_the_belt_or_the_pack() {
        let mut world = calm(2);
        clear_belt(&mut world);
        let inv = |w: &World, id: ItemId| {
            w.character
                .inventory
                .items()
                .find(|(_, it)| it.id == id)
                .map(|(place, _)| place)
        };
        // A potion goes on the belt, first cell first.
        let flask = potion(&mut world.ids);
        let flask_id = flask.id;
        put_in_front(&mut world, flask);
        assert_eq!(world.use_key(), Used::Took(flask_id));
        assert_eq!(inv(&world, flask_id), Some(items::Place::Belt(0)));
        assert_eq!(world.notice(), Some("Took Health Potion"));
        // Anything else goes in the pack.
        let charm = trinket(&mut world.ids);
        let charm_id = charm.id;
        put_in_front(&mut world, charm);
        assert_eq!(world.use_key(), Used::Took(charm_id));
        assert!(matches!(
            inv(&world, charm_id),
            Some(items::Place::Backpack(_))
        ));
        // With the belt full, a potion goes in the pack too.
        for _ in 1..items::BELT_SIZE {
            let p = potion(&mut world.ids);
            put_in_front(&mut world, p);
            assert!(matches!(world.use_key(), Used::Took(_)));
        }
        let last = potion(&mut world.ids);
        let last_id = last.id;
        put_in_front(&mut world, last);
        assert_eq!(world.use_key(), Used::Took(last_id));
        assert!(matches!(
            inv(&world, last_id),
            Some(items::Place::Backpack(_))
        ));
    }

    #[test]
    fn a_full_pack_refuses_and_leaves_the_item_where_it_lies() {
        let mut world = calm(2);
        clear_belt(&mut world);
        while world.character.inventory.free_backpack_cells() > 0 {
            let filler = trinket(&mut world.ids);
            assert!(world.character.inventory.add(filler).is_ok());
        }
        let carried = world.character.inventory.clone();
        let charm = trinket(&mut world.ids);
        put_in_front(&mut world, charm.clone());
        assert_eq!(world.use_key(), Used::PackFull);
        assert_eq!(world.notice(), Some("Your pack is full"));
        assert_eq!(world.character.inventory, carried);
        assert_eq!(world.ground.items().len(), 1);
        assert_eq!(world.ground.items()[0].item, charm);
        // It is still there to take, and still prompts.
        assert_eq!(world.prompt().as_deref(), Some("E  Take Bone Charm"));

        // A potion still finds room on the belt, the pack untouched.
        world.ground.clear();
        let flask = potion(&mut world.ids);
        let flask_id = flask.id;
        put_in_front(&mut world, flask);
        assert_eq!(world.use_key(), Used::Took(flask_id));
        assert_eq!(
            world
                .character
                .inventory
                .get(items::Place::Belt(0))
                .map(|i| i.id),
            Some(flask_id)
        );
        assert_eq!(world.character.inventory.free_backpack_cells(), 0);
    }

    #[test]
    fn dropping_from_the_inventory_puts_it_on_the_floor_to_take_back() {
        let mut world = calm(2);
        // Make sure the screen's cursor starts on something known.
        let _ = world.character.inventory.take(items::Place::Backpack(0));
        let charm = trinket(&mut world.ids);
        let id = charm.id;
        assert_eq!(
            world.character.inventory.add(charm),
            Ok(items::Place::Backpack(0))
        );
        run_ticks(&mut world, &[inventory_ui::TOGGLE_KEY], 1);
        run_ticks(&mut world, &[KeyCode::KeyX], 1);
        run_ticks(&mut world, &[inventory_ui::TOGGLE_KEY], 1);
        assert!(!world.inventory_open);
        assert!(
            world
                .character
                .inventory
                .get(items::Place::Backpack(0))
                .is_none()
        );
        assert_eq!(world.ground.items().len(), 1);
        assert_eq!(world.ground.items()[0].item.id, id);
        assert_on_open_ground(&world);

        // It lies in front of the player, to be taken straight back.
        assert_eq!(world.use_key(), Used::Took(id));
        assert!(world.ground.items().is_empty());
        assert!(
            world
                .character
                .inventory
                .items()
                .any(|(_, item)| item.id == id)
        );
    }

    #[test]
    fn shift_right_click_in_the_inventory_puts_it_on_the_floor() {
        let mut world = calm(2);
        let charm = trinket(&mut world.ids);
        let id = charm.id;
        let place = world.character.inventory.add(charm).expect("room");
        run_ticks(&mut world, &[inventory_ui::TOGGLE_KEY], 1);
        let cell = inventory_ui::Layout::new(inventory_ui::DESIGN_W, inventory_ui::DESIGN_H)
            .cell(place)
            .unwrap();
        let mut input = InputState::default();
        input.set_cursor_pos(Some(cell.center()));
        input.key(KeyCode::ShiftLeft, true);
        input.mouse_button(MouseButton::Right, true);
        world.tick(&input, DT);
        assert!(world.inventory_open);
        assert!(world.character.inventory.get(place).is_none());
        assert_eq!(world.ground.items().len(), 1);
        assert_eq!(world.ground.items()[0].item.id, id);
        assert_on_open_ground(&world);
    }

    #[test]
    fn the_inventory_pauses_the_dungeon_and_gear_feeds_the_fight() {
        let mut world = World::new(Run::new(2));
        // The character's attributes and weapon set the fighting numbers.
        assert_eq!(
            world.combat.fighter.max_health,
            world.character.max_health() as f32
        );
        // The weapon hits for the middle of its range, as Strength wields it.
        let (low, high) = world.character.inventory.damage();
        let strength = crate::derived::Derived::of(&world.character.attributes()).damage;
        assert_eq!(
            world.combat.fighter.weapon.damage,
            ((low + high) as f32 / 2.0).max(1.0) * strength
        );
        assert!(!engine::Game::wants_cursor(&world));

        // Wake the floor, then open the screen: nothing moves while it is up.
        for e in &mut world.combat.enemies {
            e.mind = crate::combat::Mind::Chasing;
        }
        run_ticks(&mut world, &[inventory_ui::TOGGLE_KEY], 1);
        assert!(world.inventory_open);
        assert!(engine::Game::wants_cursor(&world));
        let frozen = world.combat.enemies.clone();
        let stood = world.player.pos;
        let waited = world.on_floor_for;
        run_ticks(&mut world, &[KeyCode::KeyW, KeyCode::Space], 60);
        assert!(
            world.inventory_open,
            "the opening key press closed it again"
        );
        assert_eq!(world.player.pos, stood);
        assert_eq!(world.on_floor_for, waited);
        for (a, b) in world.combat.enemies.iter().zip(&frozen) {
            assert_eq!(a.pos, b.pos);
        }
        let mut ui = Ui::new(1280, 720);
        world.draw_ui(&mut ui);
        let with_screen = ui.quad_count();

        // Taking the weapon off while it is open changes the fight.
        let armed = world.combat.fighter.weapon.damage;
        if world
            .character
            .inventory
            .equipped(items::Slot::MainHand)
            .is_some()
            && world
                .character
                .inventory
                .unequip(items::Slot::MainHand)
                .is_ok()
        {
            run_ticks(&mut world, &[], 1);
            assert!(world.combat.fighter.weapon.damage < armed);
        }

        // The same key closes it and play resumes.
        run_ticks(&mut world, &[inventory_ui::TOGGLE_KEY], 1);
        assert!(!world.inventory_open);
        ui.reset(1280, 720);
        world.draw_ui(&mut ui);
        assert!(ui.quad_count() < with_screen);
        run_ticks(&mut world, &[KeyCode::KeyW], 30);
        assert_ne!(world.on_floor_for, waited);
    }

    #[test]
    fn the_character_screen_pauses_the_dungeon() {
        let mut world = World::new(Run::new(2));
        world.take_rest(crate::rest::Kind::Long);
        for e in &mut world.combat.enemies {
            e.mind = crate::combat::Mind::Chasing;
        }
        let mut ui = Ui::new(1280, 720);
        world.draw_ui(&mut ui);
        let without = ui.quad_count();
        world.combat.fighter.health = 7.4;
        run_ticks(&mut world, &[character_ui::TOGGLE_KEY], 1);
        assert!(world.character_open && !world.inventory_open);
        assert!(engine::Game::wants_cursor(&world));
        assert_eq!(world.character.health, 8, "as the fighter's stands");
        ui.reset(1280, 720);
        world.draw_ui(&mut ui);
        assert!(ui.quad_count() > without);

        // Nothing moves and no time passes while it is up.
        let frozen = world.combat.enemies.clone();
        assert!(!frozen.is_empty());
        assert!(frozen.iter().all(|e| e.prev_pos == e.pos));
        let stood = world.player.pos;
        let waited = world.on_floor_for;
        let rested = world.character.rests.clone();
        run_ticks(&mut world, &[KeyCode::KeyW, KeyCode::Space], 60);
        assert!(world.character_open);
        assert_eq!(world.player.pos, stood);
        assert_eq!(world.on_floor_for, waited);
        assert_eq!(world.character.rests, rested);
        for (a, b) in world.combat.enemies.iter().zip(&frozen) {
            assert_eq!(a.pos, b.pos);
        }

        // The same key closes it and play resumes.
        run_ticks(&mut world, &[character_ui::TOGGLE_KEY], 1);
        assert!(!world.character_open);
        assert!(!engine::Game::wants_cursor(&world));
        run_ticks(&mut world, &[KeyCode::KeyW], 30);
        assert_ne!(world.on_floor_for, waited);
    }

    #[test]
    fn the_press_that_opens_the_character_screen_does_not_close_it() {
        let mut world = calm(2);
        run_ticks(&mut world, &[character_ui::TOGGLE_KEY], 30);
        assert!(world.character_open);
        // Nor does the press that closes it open it again.
        run_ticks(&mut world, &[character_ui::TOGGLE_KEY], 30);
        assert!(!world.character_open);
    }

    #[test]
    fn the_inventory_and_the_character_screen_take_each_other_s_place() {
        let mut world = calm(2);
        for _ in 0..2 {
            // Held down, each stays up: only a fresh press swaps them.
            run_ticks(&mut world, &[character_ui::TOGGLE_KEY], 10);
            assert!(world.character_open && !world.inventory_open);
            run_ticks(&mut world, &[inventory_ui::TOGGLE_KEY], 10);
            assert!(world.inventory_open && !world.character_open);
            assert!(engine::Game::wants_cursor(&world));
        }
        // The Tab key goes round all four pages, and C comes back to the one
        // it was last on.
        for page in [Tab::Stats, Tab::Perks, Tab::Bonuses] {
            run_ticks(&mut world, &[KeyCode::Tab], 10);
            assert!(world.character_open && !world.inventory_open);
            assert_eq!(world.character_screen.page(), page);
        }
        run_ticks(&mut world, &[KeyCode::Tab], 10);
        assert!(world.inventory_open && !world.character_open);
        run_ticks(&mut world, &[character_ui::TOGGLE_KEY], 10);
        assert_eq!(world.character_screen.page(), Tab::Bonuses);
        run_ticks(&mut world, &[inventory_ui::TOGGLE_KEY], 10);
        // Closing the one that is up does not bring the other back.
        run_ticks(&mut world, &[inventory_ui::TOGGLE_KEY], 1);
        assert!(!world.inventory_open && !world.character_open);
    }

    #[test]
    fn the_map_s_key_puts_the_map_up_from_either() {
        for key in [inventory_ui::TOGGLE_KEY, character_ui::TOGGLE_KEY] {
            let mut world = calm(2);
            run_ticks(&mut world, &[key], 1);
            run_ticks(&mut world, &[map_ui::MAP_KEY], 10);
            assert!(!world.inventory_open && !world.character_open);
            assert_eq!(world.map_up, MapUp::Full);
        }
    }

    #[test]
    fn an_item_picked_up_stays_in_its_cell_when_the_character_screen_comes_up() {
        let mut world = calm(2);
        let _ = world.character.inventory.take(items::Place::Backpack(0));
        let charm = trinket(&mut world.ids);
        assert_eq!(
            world.character.inventory.add(charm),
            Ok(items::Place::Backpack(0))
        );
        let carried = world.character.inventory.clone();
        run_ticks(&mut world, &[inventory_ui::TOGGLE_KEY], 1);
        run_ticks(&mut world, &[KeyCode::Space], 1);
        assert_eq!(world.screen.held(), Some(items::Place::Backpack(0)));
        run_ticks(&mut world, &[character_ui::TOGGLE_KEY], 1);
        assert!(world.character_open && !world.inventory_open);
        assert_eq!(world.character.inventory, carried);
        run_ticks(&mut world, &[inventory_ui::TOGGLE_KEY], 1);
        assert!(world.inventory_open);
        assert_eq!(world.screen.held(), None, "let go of");
        assert_eq!(world.character.inventory, carried);
        assert!(world.ground.items().is_empty());
    }

    #[test]
    fn the_character_screen_opens_only_in_play() {
        let key = [character_ui::TOGGLE_KEY];
        for phase in [
            Phase::Dead { t: 0.0 },
            Phase::Resting {
                t: 0.0,
                kind: crate::rest::Kind::Short,
            },
            Phase::Leaving { t: 0.0 },
            Phase::Arriving { t: 0.0 },
        ] {
            let mut world = calm(2);
            world.phase = phase;
            run_ticks(&mut world, &key, 1);
            assert!(!world.character_open, "{phase:?}");
        }

        let mut world = calm(2);
        world.open_pause();
        run_ticks(&mut world, &key, 1);
        assert!(!world.character_open && world.pause.open);

        let mut world = calm(2);
        world.session.menu = Some(crate::menu::Menu::Characters);
        run_ticks(&mut world, &key, 1);
        assert!(!world.character_open);

        // In town as anywhere, but not over a keeper's screen.
        let mut world = calm(2);
        world.enter_town(3);
        world.phase = Phase::Playing;
        world.dealing = Some(Role::Trainer);
        run_ticks(&mut world, &key, 1);
        assert!(!world.character_open && world.dealing.is_some());
        world.dealing = None;
        run_ticks(&mut world, &key, 1);
        assert!(world.character_open);
    }

    #[test]
    fn each_class_fights_with_its_own_kind_of_weapon() {
        use crate::combat::Attack;
        for (class, attack) in [
            (items::Class::Barbarian, Attack::Melee),
            (items::Class::Ranger, Attack::Ranged),
            (items::Class::Mage, Attack::Magic),
        ] {
            let mut world = World::with_class(Run::new(3), class);
            assert_eq!(world.character.class, class);
            let fighter = &world.combat.fighter;
            assert_eq!(fighter.weapon.attack, attack, "{class:?}");
            assert_eq!(fighter.max_mana, world.character.max_mana() as f32);
            assert_eq!(fighter.mana, fighter.max_mana);
            assert!(world.held().is_some());

            // Attacking with it does what the kind says.
            world.combat.enemies.clear();
            let mut input = InputState::default();
            input.key(KeyCode::KeyF, true);
            let mut fired = false;
            for _ in 0..60 {
                world.tick(&input, DT);
                input.end_tick();
                fired |= world
                    .events
                    .iter()
                    .any(|e| matches!(e, Event::ShotFired { .. }));
            }
            assert_eq!(fired, attack != Attack::Melee, "{class:?}");
            if attack == Attack::Magic {
                assert!(world.combat.fighter.mana < world.combat.fighter.max_mana);
            }

            // Bare hands are a weak melee weapon (1 to 2, as Strength
            // wields it), and nothing is drawn held.
            let _ = world.character.inventory.unequip(items::Slot::MainHand);
            world.apply_gear();
            if world.held().is_none() {
                let strength = crate::derived::Derived::of(&world.character.attributes()).damage;
                assert_eq!(world.combat.fighter.weapon.attack, Attack::Melee);
                assert_eq!(world.combat.fighter.weapon.damage, 1.5 * strength);
            }

            // Dying keeps the class for the next run.
            world.restart();
            assert_eq!(world.character.class, class);
        }
    }

    /// Puts a fresh `kind` of weapon dealing 6 to 10 in `world`'s main hand.
    fn arm_with(world: &mut World, kind: items::WeaponKind) {
        let item = Item {
            id: world.ids.next(),
            name: "Test weapon".to_string(),
            rarity: items::Rarity::Common,
            kind: items::ItemKind::Weapon {
                kind,
                min_damage: 6,
                max_damage: 10,
            },
            bonuses: items::Attributes::ZERO,
            item_level: 1,
            enchants: Vec::new(),
            modifiers: Vec::new(),
        };
        let inv = &mut world.character.inventory;
        let at = inv.add(item).expect("room in the pack");
        inv.equip(at).expect("a weapon fits the main hand");
        world.apply_gear();
    }

    /// Spends a point of `world`'s on `a` and brings the fight in line.
    fn spend(world: &mut World, a: items::Attribute) {
        world.character.points += 1;
        assert!(world.character.spend_point(a));
        world.apply_gear();
    }

    /// Tiles `world`'s player walks straight ahead in `ticks` ticks.
    fn walked(world: &mut World, ticks: u32) -> f32 {
        let start = world.player.pos;
        run_ticks(world, &[KeyCode::KeyW], ticks);
        world.player.pos.distance(start)
    }

    #[test]
    fn each_spent_point_changes_what_its_attribute_governs() {
        use items::{Attribute::*, WeaponKind};
        // Steel answers to Strength and Dexterity, magic to Wisdom and
        // Intelligence, and none of them to the other pair.
        for (kind, power, speed, others) in [
            (WeaponKind::Axe, Strength, Dexterity, [Wisdom, Intelligence]),
            (WeaponKind::Bow, Strength, Dexterity, [Wisdom, Intelligence]),
            (
                WeaponKind::Staff,
                Wisdom,
                Intelligence,
                [Strength, Dexterity],
            ),
        ] {
            let mut world = calm(4);
            arm_with(&mut world, kind);
            let before = world.combat.fighter.weapon;
            for a in others.into_iter().chain([Vitality, Agility]) {
                spend(&mut world, a);
                assert_eq!(world.combat.fighter.weapon, before, "{kind:?}, {a:?}");
            }

            spend(&mut world, power);
            let hit = world.combat.fighter.weapon;
            assert!(hit.damage > before.damage, "{kind:?}");
            assert_eq!((hit.windup, hit.recover), (before.windup, before.recover));
            assert_eq!(hit, crate::derived::weapon(&world.character));

            spend(&mut world, speed);
            let quick = world.combat.fighter.weapon;
            assert_eq!(quick.damage, hit.damage, "{kind:?}");
            assert!(quick.windup < hit.windup && quick.recover < hit.recover);
            assert_eq!(quick, crate::derived::weapon(&world.character));
            // Nothing else about the weapon changes.
            assert_eq!(
                combat::Weapon {
                    damage: before.damage,
                    windup: before.windup,
                    recover: before.recover,
                    ..quick
                },
                before
            );
        }

        // Agility: a point more walks further in the same half second.
        let mut slow = calm(1);
        let mut quick = calm(1);
        for _ in 0..10 {
            spend(&mut quick, Agility);
        }
        let ticks = 30;
        let (a, b) = (walked(&mut slow, ticks), walked(&mut quick, ticks));
        assert!(b > a, "{a} then {b}");
        for (world, went) in [(&slow, a), (&quick, b)] {
            let pace = crate::derived::Derived::of(&world.character.attributes()).movement;
            let expected = crate::player::WALK_SPEED * pace * DT * ticks as f32;
            assert!((went - expected).abs() < 1e-3, "{went} for {expected}");
        }
    }

    #[test]
    fn agility_is_stamina_and_vitality_is_health_coming_back() {
        use items::Attribute::*;
        // A run starts rested, whatever the class's Agility makes of that.
        for class in items::Class::ALL {
            let world = World::with_class(Run::new(1), class);
            let fighter = &world.combat.fighter;
            assert_eq!(fighter.stamina, fighter.max_stamina, "{class:?}");
            assert_eq!(
                fighter.max_stamina,
                crate::derived::max_stamina(&world.character)
            );
        }

        // Each point of Agility is a point of stamina to fill, and fills
        // it faster.
        let regained = |world: &mut World| {
            world.combat.fighter.stamina = 0.0;
            world.combat.fighter.rested = combat::STAMINA_DELAY;
            run_ticks(world, &[], ticks_for(1.0));
            world.combat.fighter.stamina
        };
        let mut plain = calm(1);
        let mut quick = calm(1);
        for _ in 0..10 {
            spend(&mut quick, Agility);
        }
        assert_eq!(
            quick.combat.fighter.max_stamina,
            plain.combat.fighter.max_stamina + 10.0
        );
        // The points raise the top; they do not fill what they add.
        assert_eq!(
            quick.combat.fighter.stamina,
            plain.combat.fighter.max_stamina
        );
        let (a, b) = (regained(&mut plain), regained(&mut quick));
        assert!(b > a, "{a} then {b}");
        for (world, got) in [(&plain, a), (&quick, b)] {
            let rate = combat::STAMINA_REGEN * crate::derived::stamina_regen(&world.character);
            assert!((got - rate).abs() < 0.5, "{got} for {rate}");
        }
        // Neither moves with Vitality, nor health's return with Agility.
        let mut hale = calm(1);
        for _ in 0..10 {
            spend(&mut hale, Vitality);
        }
        assert_eq!(
            hale.combat.fighter.max_stamina,
            plain.combat.fighter.max_stamina
        );
        assert_eq!(
            hale.combat.fighter.stamina_regen,
            plain.combat.fighter.stamina_regen
        );
        assert_eq!(
            quick.combat.fighter.health_regen,
            plain.combat.fighter.health_regen
        );

        // Vitality: wounds close by themselves, faster with more of it,
        // and slowly either way.
        let mended = |world: &mut World| {
            world.combat.fighter.health = 10.0;
            run_ticks(world, &[], ticks_for(10.0));
            world.combat.fighter.health - 10.0
        };
        let (a, b) = (mended(&mut plain), mended(&mut hale));
        assert!(a > 0.0 && b > a, "{a} then {b}");
        for (world, got) in [(&plain, a), (&hale, b)] {
            let expected = 10.0 * crate::derived::health_regen(&world.character);
            assert!((got - expected).abs() < 0.01, "{got} for {expected}");
            // A minute is worth less than a tenth of the bar.
            assert!(6.0 * got < 0.1 * world.combat.fighter.max_health);
        }
    }

    #[test]
    fn stamina_follows_agility_gear_on_and_off() {
        let mut world = calm(1);
        let rested = world.combat.fighter.max_stamina;
        let mut bonuses = items::Attributes::ZERO;
        bonuses.set(items::Attribute::Agility, 8);
        let ring = Item {
            id: world.ids.next(),
            name: "Test ring".to_string(),
            rarity: items::Rarity::Rare,
            kind: items::ItemKind::Ring,
            bonuses,
            item_level: 1,
            enchants: Vec::new(),
            modifiers: Vec::new(),
        };
        let at = world.character.inventory.add(ring).expect("room");
        world.character.inventory.equip(at).expect("a ring slot");
        world.apply_gear();
        assert_eq!(world.combat.fighter.max_stamina, rested + 8.0);
        // Filled to the new top, then the ring comes off: the stamina it
        // held goes with it.
        world.combat.fighter.stamina = world.combat.fighter.max_stamina;
        let worn = items::Slot::ALL
            .into_iter()
            .find(|&slot| {
                world
                    .character
                    .inventory
                    .equipped(slot)
                    .is_some_and(|item| item.name == "Test ring")
            })
            .expect("the ring is worn");
        world.character.inventory.unequip(worn).expect("room");
        world.apply_gear();
        assert_eq!(world.combat.fighter.max_stamina, rested);
        assert_eq!(world.combat.fighter.stamina, rested);
    }

    #[test]
    fn gear_bonuses_count_the_same_as_spent_points() {
        use items::Attribute::*;
        let raised = [Strength, Agility, Dexterity];
        let mut trained = calm(1);
        for a in raised {
            for _ in 0..5 {
                spend(&mut trained, a);
            }
        }
        let mut ringed = calm(1);
        let mut bonuses = items::Attributes::ZERO;
        for a in raised {
            bonuses.set(a, 5);
        }
        let ring = Item {
            id: ringed.ids.next(),
            name: "Test ring".to_string(),
            rarity: items::Rarity::Rare,
            kind: items::ItemKind::Ring,
            bonuses,
            item_level: 1,
            enchants: Vec::new(),
            modifiers: Vec::new(),
        };
        let inv = &mut ringed.character.inventory;
        let at = inv.add(ring).expect("room in the pack");
        inv.equip(at).expect("a ring fits a ring slot");
        ringed.apply_gear();

        assert_eq!(
            trained.character.attributes(),
            ringed.character.attributes()
        );
        assert_eq!(trained.combat.fighter.weapon, ringed.combat.fighter.weapon);
        let plain = calm(1).combat.fighter.weapon;
        assert!(ringed.combat.fighter.weapon.damage > plain.damage);
        assert!(ringed.combat.fighter.weapon.windup < plain.windup);
        let went = walked(&mut ringed, 30);
        assert_eq!(walked(&mut trained, 30), went);
        assert!(walked(&mut calm(1), 30) < went);
    }

    #[test]
    fn the_fight_knows_how_much_armour_is_worn() {
        use items::Slot;
        let mut world = calm(1);
        // A run starts in a chest piece at least.
        let worn = world.character.inventory.armour();
        assert!(worn > 0);
        assert_eq!(world.combat.fighter.armour, worn as f32);
        // Taken off, it is gone from the fight too; put back, it returns.
        let at = world
            .character
            .inventory
            .unequip(Slot::Chest)
            .expect("room in the pack");
        world.apply_gear();
        assert!(world.combat.fighter.armour < worn as f32);
        assert_eq!(
            world.combat.fighter.armour,
            world.character.inventory.armour() as f32
        );
        world.character.inventory.equip(at).expect("it fits");
        world.apply_gear();
        assert_eq!(world.combat.fighter.armour, worn as f32);
        // And a blow is the lighter for it.
        let fighter = &world.combat.fighter;
        assert!(fighter.armoured(8.0) < 8.0);
        assert!(
            (fighter.armoured(8.0) - 8.0 * (1.0 - combat::turned(worn as f32, 8.0))).abs() < 1e-4
        );
    }

    #[test]
    fn the_fight_knows_what_enchants_are_worn() {
        use crate::enchants::{Enchant, Enchantment, Gear};
        use items::Slot;
        let mut world = calm(1);
        assert_eq!(world.combat.fighter.gear, Gear::NONE);
        // Bare hands, to begin with: the guard they give is a poor one.
        for slot in [Slot::MainHand, Slot::OffHand] {
            if world.character.inventory.equipped(slot).is_some() {
                world.character.inventory.unequip(slot).expect("room");
            }
        }
        world.apply_gear();
        let fists = world.combat.fighter.weapon;
        assert_eq!(world.combat.fighter.block_share, combat::BARE_BLOCK);

        let gloves = Item {
            id: world.ids.next(),
            name: "Test gloves".to_string(),
            rarity: items::Rarity::Epic,
            kind: items::ItemKind::Armour {
                slot: Slot::Hands,
                armour: 1,
            },
            bonuses: items::Attributes::ZERO,
            item_level: 1,
            enchants: vec![
                Enchantment {
                    kind: Enchant::Riposte,
                    power: 40,
                },
                Enchantment {
                    kind: Enchant::Flurry,
                    power: 4,
                },
            ],
            modifiers: vec![crate::modifiers::Modification {
                kind: crate::modifiers::Modifier::BareHands,
                power: 4,
            }],
        };
        if world.character.inventory.equipped(Slot::Hands).is_some() {
            world
                .character
                .inventory
                .unequip(Slot::Hands)
                .expect("room");
        }
        let at = world.character.inventory.add(gloves).expect("room");
        // In the pack they change nothing.
        world.apply_gear();
        assert_eq!(world.combat.fighter.gear, Gear::NONE);
        world
            .character
            .inventory
            .equip(at)
            .expect("gloves fit hands");
        world.apply_gear();

        let fighter = &mut world.combat.fighter;
        assert_eq!(fighter.gear.riposte, 0.4);
        assert_eq!(fighter.gear.flurry, 0.04);
        // The fists hit harder and guard as a weapon does.
        assert!(fighter.weapon.damage > fists.damage + 3.9);
        assert_eq!(fighter.block_share, crate::derived::IRON_BLOCK);
        assert_eq!(
            (fighter.weapon.windup, fighter.weapon.reach),
            (fists.windup, fists.reach)
        );

        // Taken off, they take their count and their opening with them.
        fighter.flurry = 3;
        fighter.flurry_left = 1.0;
        fighter.riposte = 1.0;
        world
            .character
            .inventory
            .unequip(Slot::Hands)
            .expect("room");
        world.apply_gear();
        let fighter = &world.combat.fighter;
        assert_eq!(fighter.gear, Gear::NONE);
        assert_eq!((fighter.flurry, fighter.riposte), (0, 0.0));
        assert_eq!(fighter.weapon, fists);
        assert_eq!(fighter.block_share, combat::BARE_BLOCK);
    }

    #[test]
    fn a_nova_and_a_blink_flash_and_a_war_cry_shudders_the_view() {
        use crate::skills::Skill;
        let mut world = World::with_class(Run::new(3), items::Class::Mage);
        world.combat.enemies.clear();
        world
            .combat
            .fighter
            .learn([Some(Skill::Nova), Some(Skill::Blink)]);
        world.combat.fighter.mana = world.combat.fighter.max_mana;
        let kinds = |world: &World| world.flashes.iter().map(|f| f.kind).collect::<Vec<_>>();
        // A nova bursts round where the mage stands.
        let at = world.player.pos;
        run_ticks(&mut world, &[SKILL_KEYS[0]], 1);
        let mut ticks = 0;
        while world.flashes.is_empty() && ticks < 120 {
            run_ticks(&mut world, &[], 1);
            ticks += 1;
        }
        assert_eq!(kinds(&world), [actors::FlashKind::Nova]);
        assert!(world.flashes[0].pos.distance(at) < 0.3);
        run_ticks(
            &mut world,
            &[],
            ticks_for(actors::FlashKind::Nova.life()) + 30,
        );
        assert!(world.flashes.is_empty());
        // Each of the raised that bursts, a mark, a slam and poison drawn
        // flash where they happen: told by the fight's events, which are
        // taken from the tick they are thrown in.
        let (kind, there) = (combat::EnemyKind::Ghoul, at + Vec2::splat(0.5));
        world.thrown = vec![
            Event::AllyBurst { kind, pos: there },
            Event::Marked { kind, pos: there },
            Event::Slammed { kind, pos: there },
            Event::PoisonSpent {
                kind,
                pos: there,
                share: 1.0,
            },
            Event::Blast {
                pos: there,
                radius: 1.5,
            },
            Event::FrostBurst { pos: there },
            Event::EnemyFeatDone {
                kind: combat::EnemyKind::Mourner,
                feat: combat::Feat::Keen,
                pos: there,
            },
            Event::EnemyFeatDone {
                kind: combat::EnemyKind::Grub,
                feat: combat::Feat::Erupt,
                pos: there,
            },
        ];
        run_ticks(&mut world, &[], 1);
        use actors::FlashKind::{Blast, Keen, Mark, Nova, Slam, Slammed, Unbound, Venom};
        let heard = combat::EnemyKind::Mourner.keen().unwrap().radius;
        let lit = [
            Unbound,
            Mark,
            Slammed,
            Venom,
            Blast(1.5),
            Nova,
            Keen(heard),
            Slam(combat::EnemyKind::Grub),
        ];
        assert_eq!(kinds(&world), lit);
        assert_eq!(crate::frost::REACH, crate::combat::NOVA_RADIUS);
        assert!(world.flashes.iter().all(|f| f.pos == there));
        run_ticks(&mut world, &[], ticks_for(Keen(heard).life()) + 30);
        assert!(world.flashes.is_empty());
        // A blink flashes at either end of its step.
        run_ticks(&mut world, &[SKILL_KEYS[1]], 1);
        let mut ticks = 0;
        while world.flashes.is_empty() && ticks < 60 {
            run_ticks(&mut world, &[], 1);
            ticks += 1;
        }
        assert_eq!(kinds(&world), [actors::FlashKind::Blink; 2]);
        assert_eq!(world.flashes[1].pos, world.player.pos);

        // A war cry shudders the view while it is under way, from nothing
        // as it starts to nothing as it ends; a whirl leaves it still.
        let fighter = |skill, swing| combat::Fighter {
            acting: Some(skill),
            swing,
            ..combat::Fighter::default()
        };
        let mut shook = 0.0f32;
        for skill in [Skill::WarCry, Skill::Whirl] {
            let (windup, recover) = fighter(skill, combat::Swing::Ready).swing_times();
            for i in 0..=40 {
                let t = i as f32 / 40.0;
                for swing in [
                    combat::Swing::WindingUp { t: t * windup },
                    combat::Swing::Recovering { t: t * recover },
                ] {
                    let (dip, nod) = camera_cue(&fighter(skill, swing));
                    assert!(dip.abs() < 0.01 && nod.abs() < 0.02, "{skill:?}");
                    if skill == Skill::Whirl {
                        assert_eq!((dip, nod), (0.0, 0.0));
                    }
                    shook = shook.max(nod.abs());
                }
            }
            let start = fighter(skill, combat::Swing::WindingUp { t: 0.0 });
            let end = fighter(skill, combat::Swing::Recovering { t: recover });
            assert_eq!(camera_cue(&start), (0.0, 0.0), "{skill:?}");
            assert_eq!(camera_cue(&end), (0.0, 0.0), "{skill:?}");
        }
        assert!(shook > 0.005, "{shook}");
    }

    #[test]
    fn a_bolt_s_landing_flashes_and_a_dry_cast_marks_the_mana_bar() {
        let mut world = World::with_class(Run::new(3), items::Class::Mage);
        world.combat.enemies.clear();
        // Cast at the nearest wall and wait for it to land.
        let mut landed = false;
        let mut input = InputState::default();
        input.key(KeyCode::KeyF, true);
        for _ in 0..600 {
            world.tick(&input, DT);
            input.end_tick();
            if !world.flashes.is_empty() {
                landed = true;
                break;
            }
        }
        assert!(landed, "no bolt ever landed");
        // The flash fades away by itself.
        run_ticks(&mut world, &[], ticks_for(actors::FLASH_TIME) + 60);
        assert!(world.flashes.is_empty());

        // With the pool empty, a cast fizzles and the bar shows it briefly.
        world.combat.fighter.mana = 0.0;
        world.combat.fighter.max_mana = 0.0;
        run_ticks(&mut world, &[KeyCode::KeyF], 2);
        assert!(world.fizzle > 0.0);
        run_ticks(&mut world, &[], ticks_for(FIZZLE_TIME) + 60);
        assert_eq!(world.fizzle, 0.0);
    }

    #[test]
    fn fade_scales_all_light() {
        let player = Player::new(Vec2::new(3.5, 4.5), 0.0);
        // With a light carried, so that there is one to fade.
        let torch = Some(items::LightSource::Torch);
        let dark = frame_params(&player, 1.0, 0.0, 0.0, torch);
        assert_eq!(dark.lighting.light_color, Vec3::ZERO);
        assert_eq!(dark.lighting.ambient, Vec3::ZERO);
        assert_eq!(dark.lighting.fog_color, Vec3::ZERO);
        let half = frame_params(&player, 1.0, 0.0, 0.5, torch);
        let full = frame_params(&player, 1.0, 0.0, 1.0, torch);
        assert!(full.lighting.light_color.length() > 0.1);
        assert!((half.lighting.light_color * 2.0 - full.lighting.light_color).length() < 1e-5);
        assert!((half.lighting.fog_color * 2.0 - full.lighting.fog_color).length() < 1e-6);
        assert!((half.lighting.ambient * 2.0 - full.lighting.ambient).length() < 1e-6);
    }

    #[test]
    fn given_perks_are_all_there_are_with_one_side_of_each_pick() {
        use items::PerkState::{Closed, Trained};
        for class in items::Class::ALL {
            for side in [0, 1] {
                let mut world = World::with_class(Run::new(5), class);
                world.give_perks(side);
                for (i, perk) in world.character.perks.iter().enumerate() {
                    let rival = crate::training::rival(class, i);
                    let own = rival.is_none_or(|r| (r < i) == (side == 1));
                    let state = if own { Trained } else { Closed };
                    assert_eq!(perk.state, state, "{class:?} {}", perk.name);
                }
                let skills = crate::training::skills(&world.character);
                assert_eq!(world.combat.fighter.skills, skills);
            }
        }
    }

    #[test]
    fn given_skills_are_the_class_s_own_on_their_keys_and_ready() {
        use crate::skills::SLOTS;
        for class in items::Class::ALL {
            let mut world = World::with_class(Run::new(5), class);
            assert_eq!(world.combat.fighter.skills, [None; SLOTS], "{class:?}");
            let coin = world.character.currency;
            world.give_skills();
            let fighter = &world.combat.fighter;
            let taught: Vec<_> = crate::training::catalogue(class)
                .iter()
                .filter_map(|d| d.skill)
                .collect();
            assert_eq!(taught.len(), SLOTS, "{class:?}");
            for slot in 0..SLOTS {
                let skill = fighter.skills[slot].expect("a skill on every key");
                assert!(taught.contains(&skill), "{class:?}: {skill:?}");
                assert_eq!(skill.def().slot, slot);
                assert_eq!(fighter.cooldown_progress(slot), 1.0, "ready");
            }
            // Trained as the trainer would have it, at a level that allows
            // it, for nothing, and whole.
            assert_eq!(crate::training::skills(&world.character), fighter.skills);
            let top = crate::training::SKILL_LEVELS.into_iter().max().unwrap();
            assert_eq!(world.character.level, top);
            assert_eq!(world.character.currency, coin);
            assert_eq!(fighter.health, fighter.max_health);
            assert_eq!(fighter.stamina, fighter.max_stamina);
            assert_eq!(world.character.health, world.character.max_health());
            // The perks are left as they were: only the skills are trained.
            let perks = crate::training::catalogue(class)
                .iter()
                .zip(&world.character.perks);
            for (def, perk) in perks {
                let trained = perk.state == items::PerkState::Trained;
                assert_eq!(trained, def.skill.is_some(), "{}", def.name);
            }
        }
        // A character already past that level keeps theirs.
        let mut world = World::with_class(Run::new(5), items::Class::Mage);
        world.character.level = 12;
        world.give_skills();
        assert_eq!(world.character.level, 12);
        assert!(world.combat.fighter.skills.iter().all(Option::is_some));
    }

    #[test]
    fn the_player_carries_no_light_but_a_torch_or_a_lantern_equipped() {
        use items::LightSource;
        let mut world = World::new(Run::new(5));
        // Whatever a new character starts with, it comes off first.
        for slot in [items::Slot::OffHand, items::Slot::Lantern] {
            let _ = world.character.inventory.take(items::Place::Equipped(slot));
        }
        assert_eq!(world.light(), None);
        let dark = world.frame_params(1.0).lighting;
        // Nothing shines from the player: the ambient and the fog are all
        // the frame brings, at any moment of the flicker.
        assert_eq!(dark.light_color, Vec3::ZERO);
        assert_eq!((dark.ambient, dark.fog_color), (AMBIENT, FOG_COLOR));
        world.time = 3.7;
        assert_eq!(world.frame_params(0.5).lighting.light_color, Vec3::ZERO);
        // One in the pack lights nothing.
        let id = world.ids.next();
        let at = world
            .character
            .inventory
            .add(crate::loot::torch(id))
            .unwrap();
        assert_eq!(world.light(), None);
        // In the off hand it shines at the strength set for it, wavering a
        // little, and changes nothing else about the frame.
        world.character.inventory.equip(at).unwrap();
        assert_eq!(world.light(), Some(LightSource::Torch));
        let lit = world.frame_params(1.0).lighting;
        let full = HAND_TORCH.color * HAND_TORCH.intensity;
        assert!((lit.light_color - full).length() < 0.1 * full.length());
        assert_eq!(lit.light_radius, HAND_TORCH.radius);
        assert_eq!((lit.ambient, lit.fog_color), (dark.ambient, dark.fog_color));
        // A lantern at the belt outshines it, with the torch still held,
        // and reaches further.
        assert!(world.give_light(LightSource::Lantern));
        assert!(
            world
                .character
                .inventory
                .equipped(items::Slot::OffHand)
                .is_some()
        );
        assert_eq!(world.light(), Some(LightSource::Lantern));
        let lantern = world.frame_params(1.0).lighting;
        assert!(lantern.light_color.length() > lit.light_color.length());
        assert!(lantern.light_radius > lit.light_radius);
        // Taken off, the torch is the light again; that off too, none.
        world
            .character
            .inventory
            .unequip(items::Slot::Lantern)
            .unwrap();
        assert_eq!(world.light(), Some(LightSource::Torch));
        world
            .character
            .inventory
            .unequip(items::Slot::OffHand)
            .unwrap();
        assert_eq!(world.frame_params(1.0).lighting.light_color, Vec3::ZERO);
    }

    #[test]
    fn a_torch_wavers_and_a_lantern_burns_steadier() {
        use items::LightSource;
        let player = Player::new(Vec2::new(3.5, 4.5), 0.0);
        // How far the light swings over a few seconds, as a share of it.
        let swing = |source: LightSource| {
            let at = |t: f32| {
                frame_params(&player, 1.0, t, 1.0, Some(source))
                    .lighting
                    .light_color
                    .x
            };
            let seen: Vec<f32> = (0..400).map(|i| at(i as f32 * 0.01)).collect();
            let (lo, hi) = seen
                .iter()
                .fold((f32::MAX, f32::MIN), |(lo, hi), &v| (lo.min(v), hi.max(v)));
            (hi - lo) / hi
        };
        let (torch, lantern) = (swing(LightSource::Torch), swing(LightSource::Lantern));
        assert!(torch > 0.08 && torch < 0.25, "{torch}");
        assert!(lantern > 0.0 && lantern < torch * 0.5, "{lantern}");
        // The torch is held out to the left, in the off hand; the lantern
        // hangs lower, at the belt. Both a little ahead, below the eyes.
        let hold = |source| {
            let f = frame_params(&player, 1.0, 0.0, 1.0, Some(source));
            f.lighting.light_pos - f.camera.position
        };
        let (torch, lantern) = (hold(LightSource::Torch), hold(LightSource::Lantern));
        // Facing north (yaw 0): right is +x, ahead is -z.
        assert!(torch.x < -0.1 && lantern.x > 0.0, "{torch} {lantern}");
        assert!(torch.z < 0.0 && lantern.z < 0.0);
        assert!(lantern.y < torch.y && torch.y < 0.0);
        // The torch's light is on the side and at the height its flame is
        // drawn at, and both lights stay inside the player's own girth, so
        // neither passes into a wall the player is pressed against.
        let flame = crate::actors::HELD_TORCH_FLAME;
        assert!(flame.x < 0.0 && (HAND_TORCH.hold.z - flame.z).abs() < 1e-6);
        for held in [HAND_TORCH, LANTERN] {
            assert!(held.hold.truncate().length() < crate::player::RADIUS);
        }
    }

    /// 8-bit sRGB to linear light.
    fn linear(hex: u32) -> Vec3 {
        let c = |shift: u32| {
            let v = ((hex >> shift) & 0xff) as f32 / 255.0;
            if v <= 0.04045 {
                v / 12.92
            } else {
                ((v + 0.055) / 1.055).powf(2.4)
            }
        };
        Vec3::new(c(16), c(8), c(0))
    }

    #[test]
    fn the_dark_is_a_warm_neutral_murk_and_never_black() {
        // The fog is ART.md's "Deep murk".
        assert!((FOG_COLOR - linear(0x0e0d0b)).length() < 1e-4);
        let player = Player::new(Vec2::new(3.5, 4.5), 0.0);
        let l = frame_params(&player, 1.0, 0.0, 1.0, Some(items::LightSource::Torch)).lighting;
        // Warm-neutral: a little more red than blue, in the ambient and the
        // fog alike, but nowhere near the firelight's orange.
        for c in [l.ambient, l.fog_color] {
            assert!(c.min_element() > 0.0, "black: {c}");
            assert!(c.x > c.y && c.y > c.z, "not warm: {c}");
            assert!(c.x < 2.0 * c.z, "too orange: {c}");
        }
        // A carried light is warm and the fog is a gentle ramp.
        assert!(l.light_color.x > l.light_color.y && l.light_color.y > l.light_color.z);
        assert!(l.fog_end - l.fog_start > 10.0);
        // A torch in the hand is weaker and shorter-ranged than one on a
        // wall. A lantern is a bit more than the hand torch in both, and
        // still weaker than the wall's.
        const {
            assert!(HAND_TORCH.radius < crate::torches::TORCH_RADIUS);
            assert!(HAND_TORCH.intensity < crate::torches::TORCH_INTENSITY);
            assert!(LANTERN.radius > HAND_TORCH.radius);
            assert!(LANTERN.radius < 1.5 * HAND_TORCH.radius);
            assert!(LANTERN.intensity > HAND_TORCH.intensity);
            assert!(LANTERN.intensity < 1.5 * HAND_TORCH.intensity);
            assert!(LANTERN.intensity < crate::torches::TORCH_INTENSITY);
        }
    }

    /// The most the ambient and the fog may give, as linear luminance: the
    /// ceiling that keeps the unlit dungeon from drifting bright again.
    const MAX_AMBIENT_LUMINANCE: f32 = 0.015;
    const MAX_FOG_LUMINANCE: f32 = 0.005;

    /// Linear luminance (Rec. 709) of a linear RGB colour.
    fn luminance(c: Vec3) -> f32 {
        c.dot(Vec3::new(0.2126, 0.7152, 0.0722))
    }

    #[test]
    fn the_dungeon_is_dark_and_only_the_fire_lights_it() {
        use crate::torches::{TORCH_INTENSITY, TORCH_LIGHT, TORCH_RADIUS};
        let player = Player::new(Vec2::new(3.5, 4.5), 0.0);
        let l = frame_params(&player, 1.0, 0.0, 1.0, None).lighting;
        // Nothing shines from the player by default.
        assert_eq!(l.light_color, Vec3::ZERO);
        // The unlit dungeon stays dark: a ceiling on the ambient and the
        // fog, so the scene cannot drift bright again by small nudges.
        assert!(
            luminance(l.ambient) <= MAX_AMBIENT_LUMINANCE,
            "{}",
            l.ambient
        );
        assert!(
            luminance(l.fog_color) <= MAX_FOG_LUMINANCE,
            "{}",
            l.fog_color
        );
        // The far field fades to something no brighter than an unlit wall,
        // so distance reads as deeper dark, not as a glowing haze.
        assert!(luminance(l.fog_color) < luminance(l.ambient) * 0.5);
        // Light comes from fire: within a tile of a torch (or of a carried
        // light, when there is one) it is many times the ambient, so the
        // pools stand out.
        // The shader's falloff: windowed to the radius, over 1 + d * d.
        let light = |color: Vec3, radius: f32, d: f32| {
            let x = (d / radius).min(1.0);
            luminance(color) * (1.0 - x * x).powi(2) / (1.0 + d * d)
        };
        let ambient = luminance(AMBIENT);
        let carried = HAND_TORCH.color * HAND_TORCH.intensity;
        let torch = TORCH_LIGHT * TORCH_INTENSITY;
        assert!(light(carried, HAND_TORCH.radius, 1.0) > 8.0 * ambient);
        assert!(light(torch, TORCH_RADIUS, 1.0) > 20.0 * ambient);
        // And the pools are small: by four tiles a torch gives no more than
        // a few times the ambient, so there is real dark between them.
        let far = light(torch, TORCH_RADIUS, 4.0);
        assert!(far < 3.0 * ambient, "{far} vs {ambient}");
    }

    #[test]
    fn floors_come_furnished_and_each_new_floor_afresh() {
        let mut world = calm(4);
        assert!(!world.combat.props.is_empty() && !world.litter.is_empty());
        // As the floor, its torches and the seed say, and nothing else.
        let again = decor::place(&world.floor, &world.torches, world.run.seed);
        assert_eq!(world.combat.props, again.props);
        assert_eq!(world.litter, again.litter);

        let first = world.combat.props.clone();
        world.upload_done_for_test();
        world.descend();
        assert!(
            world.mesh_dirty,
            "the new floor's litter is not in the mesh"
        );
        assert_ne!(world.combat.props, first);
        let again = decor::place(&world.floor, &world.torches, world.run.seed);
        assert_eq!(world.combat.props, again.props);
        assert_eq!(world.litter, again.litter);
        assert!(world.combat.props.iter().all(|p| p.stands()));

        // A new run starts whole again, whatever was smashed in the last.
        for prop in &mut world.combat.props {
            prop.strike(2);
        }
        world.restart();
        // (It starts in town, which holds nothing to smash.)
        assert!(world.combat.props.is_empty() && world.litter.is_empty());
        world.leave_town();
        assert!(!world.combat.props.is_empty());
        assert!(world.combat.props.iter().all(|p| p.stands()));
    }

    /// A container on the floor with open ground to one side of it: its
    /// index, and the player stood there facing it, close enough to hit.
    fn container_to_smash(world: &World) -> Option<(usize, Player)> {
        let solids = world.solids();
        for (i, prop) in world.combat.props.iter().enumerate() {
            if !prop.kind.holds_loot() {
                continue;
            }
            for dir in [Vec2::X, Vec2::NEG_X, Vec2::Y, Vec2::NEG_Y] {
                let stand = prop.pos + dir * (prop.radius() + crate::player::RADIUS + 0.15);
                let clear = !crate::collision::overlaps_wall(
                    &world.floor,
                    stand,
                    crate::player::RADIUS + 0.02,
                ) && solids
                    .iter()
                    .all(|&(c, r)| c.distance(stand) >= r + crate::player::RADIUS + 0.02);
                if clear {
                    return Some((i, Player::new(stand, yaw_of(-dir))));
                }
            }
        }
        None
    }

    #[test]
    fn a_swing_smashes_the_barrel_in_front_of_the_player() {
        let mut smashed = 0;
        for seed in 1..=8 {
            let mut world = calm(seed);
            let Some((i, stand)) = container_to_smash(&world) else {
                continue;
            };
            world.player = stand;
            let before = world.player.pos;
            let standing = world.combat.props.iter().filter(|p| p.stands()).count();
            attack_ticks(&mut world, 30);
            assert!(
                !world.combat.props[i].stands(),
                "seed {seed}: {:?} still stands",
                world.combat.props[i]
            );
            // It was the one in front, and the player was not shoved about.
            let left = world.combat.props.iter().filter(|p| p.stands()).count();
            assert!(left < standing && left + 3 >= standing, "seed {seed}");
            assert!(world.player.pos.distance(before) < 1e-3);
            // Where it stood is open ground now.
            world.player = Player::new(world.combat.props[i].pos, 0.0);
            run_ticks(&mut world, &[], 3);
            assert!(world.player.pos.distance(world.combat.props[i].pos) < 1e-3);
            smashed += 1;
        }
        assert!(
            smashed >= 6,
            "only {smashed} floors had a barrel to stand at"
        );
    }

    #[test]
    fn what_a_smashed_container_held_lies_where_it_stood() {
        let (mut held, mut containers) = (0, 0);
        for seed in 1..=10 {
            let mut world = calm(seed);
            // What each will hold, rolled apart from the world.
            let mut ids = ItemIds::new();
            let expected: usize = world
                .combat
                .props
                .iter()
                .filter_map(|p| p.kind.holds().map(|source| (p, source)))
                .map(|(p, source)| {
                    loot::roll(
                        source,
                        world.run.depth,
                        world.character.class,
                        &mut world.loot_rng(p.loot_seed),
                        &mut ids,
                    )
                    .len()
                })
                .sum();
            // Smash everything on the floor, furniture too.
            world.events = world
                .combat
                .props
                .iter_mut()
                .map(|p| {
                    p.strike(2);
                    Event::PropBroken {
                        kind: p.kind,
                        pos: p.pos,
                        loot_seed: p.loot_seed,
                    }
                })
                .collect();
            // A coffer or a reliquary always holds something; of the many
            // barrels, crates and urns most hold nothing.
            let troves = world
                .combat
                .props
                .iter()
                .filter(|p| p.kind.holds_loot() && !p.kind.is_breakable())
                .count();
            containers += world
                .combat
                .props
                .iter()
                .filter(|p| p.kind.is_breakable())
                .count();
            world.drop_enemy_loot();
            assert_eq!(world.ground.items().len(), expected, "seed {seed}");
            assert!(expected >= troves, "seed {seed}: an empty trove");
            assert_on_open_ground(&world);
            // Each lies by a container that was smashed.
            for lying in world.ground.items() {
                let near = world
                    .combat
                    .props
                    .iter()
                    .filter(|p| p.kind.holds_loot())
                    .map(|p| p.pos.distance(lying.pos))
                    .fold(f32::MAX, f32::min);
                assert!(near < 1.5, "seed {seed}: {near} from any container");
            }
            held += expected - troves.min(expected);
        }
        // Most hold nothing; a few hold something. (A trove's second and
        // third finds are counted with them, and change nothing.)
        assert!(held >= 5 && held * 8 < containers, "{held} of {containers}");
    }

    // ----- the kiter: holding attack and backing away, and nothing else ------

    /// How one stand of the kiter's went.
    struct Stand {
        /// The share of their health it cost them.
        lost: f32,
        kills: u32,
        died: bool,
        /// Whether anything laid a hand on them at all.
        touched: bool,
        seconds: f32,
    }

    /// The kiter's stands on one floor: a character of `class` who, time
    /// after time, takes up a place as far from an idle enemy as their
    /// weapon carries (four tiles at least), in plain sight of it, healed
    /// and rested, and then only ever holds attack and backs straight away,
    /// turning to face whatever has noticed them and is nearest. Each stand
    /// lasts until nothing that has noticed them lives, they die, or 45
    /// seconds pass. Up to `stands` of them.
    fn kiter_stands(class: items::Class, seed: u64, depth: u32, stands: usize) -> Vec<Stand> {
        stands_of(class, seed, depth, stands, false)
    }

    /// [`kiter_stands`], or with `brawl` the opposite sort of player: one
    /// who starts six tiles off, walks straight at whatever is nearest and
    /// clicks attack over and over, never guarding, dodging or giving
    /// ground.
    fn stands_of(
        class: items::Class,
        seed: u64,
        depth: u32,
        stands: usize,
        brawl: bool,
    ) -> Vec<Stand> {
        use crate::{
            combat::{Mind, line_of_sight},
            grid::TileGrid,
        };
        let mut world = World::with_class(Run::at_depth(seed, depth), class);
        // Below the first floor they come as one who has kept up on the
        // way down: a starting kit is no measure of anything there.
        if depth > 1 {
            world.character =
                crate::shop::in_the_world::matched::kept_up_character(class, seed, depth);
            world.apply_gear();
        }
        let range = if brawl {
            6.5
        } else {
            crate::derived::weapon(&world.character).shot_range
        };
        assert!(
            range > 0.0,
            "{class:?} does not start with something that shoots"
        );
        let mut out = Vec::new();
        let mut tried: Vec<u64> = Vec::new();
        while out.len() < stands {
            // The idle enemy nearest the way in that has not been tried.
            let entrance = centre(world.floor.entrance);
            let Some(target) = world
                .combat
                .enemies
                .iter()
                .filter(|e| e.is_alive() && e.mind == Mind::Idle)
                .filter(|e| !tried.contains(&e.loot_seed))
                .min_by(|a, b| {
                    a.pos
                        .distance(entrance)
                        .total_cmp(&b.pos.distance(entrance))
                })
                .map(|e| (e.loot_seed, e.pos))
            else {
                break;
            };
            tried.push(target.0);
            // The furthest open tile in sight of it within the weapon's
            // carry.
            let mut place: Option<(f32, Vec2)> = None;
            for y in 0..world.floor.height as i32 {
                for x in 0..world.floor.width as i32 {
                    if world.floor.blocks(x, y) {
                        continue;
                    }
                    let at = Vec2::new(x as f32 + 0.5, y as f32 + 0.5);
                    let d = at.distance(target.1);
                    if d < 4.0 || d > range - 0.5 || !line_of_sight(&world.floor, at, target.1) {
                        continue;
                    }
                    if world.combat.solids().any(|(c, r)| c.distance(at) < r + 0.4) {
                        continue;
                    }
                    if place.is_none_or(|(best, _)| d > best) {
                        place = Some((d, at));
                    }
                }
            }
            let Some((_, at)) = place else {
                continue;
            };
            world.player.pos = at;
            world.player.prev_pos = at;
            world.combat.shots.clear();
            let fighter = &mut world.combat.fighter;
            fighter.health = fighter.max_health;
            fighter.stamina = fighter.max_stamina;
            fighter.mana = fighter.max_mana;
            let (health, kills) = (fighter.health, world.kills);
            let mut input = InputState::default();
            let mut stand = Stand {
                lost: 0.0,
                kills: 0,
                died: false,
                touched: false,
                seconds: 0.0,
            };
            for tick in 0..(45.0 / DT) as u32 {
                let me = world.player.pos;
                let nearest = || {
                    world
                        .combat
                        .enemies
                        .iter()
                        .filter(|e| e.is_after_the_player())
                        .map(|e| e.pos)
                        .min_by(|a, b| a.distance(me).total_cmp(&b.distance(me)))
                };
                let awake = nearest();
                let still_there = world
                    .combat
                    .enemies
                    .iter()
                    .any(|e| e.is_alive() && e.loot_seed == target.0);
                if awake.is_none() && (!still_there || tick > 120) {
                    break;
                }
                let aim = awake.unwrap_or(target.1) - me;
                world.player.yaw = aim.x.atan2(-aim.y);
                if brawl {
                    input.key(KeyCode::KeyF, tick % 2 == 0);
                    input.key(KeyCode::KeyW, aim.length() > 1.0);
                } else {
                    input.mouse_button(MouseButton::Left, true);
                    input.key(KeyCode::KeyS, awake.is_some());
                }
                world.tick(&input, DT);
                input.end_tick();
                stand.seconds += DT;
                stand.touched |= world
                    .events
                    .iter()
                    .any(|e| matches!(e, Event::PlayerHit { .. } | Event::Blocked { .. }));
                if world.combat.fighter.is_dead() || matches!(world.phase, Phase::Dead { .. }) {
                    stand.died = true;
                    break;
                }
            }
            stand.lost = if stand.died {
                1.0
            } else {
                ((health - world.combat.fighter.health) / health).max(0.0)
            };
            stand.kills = world.kills.saturating_sub(kills);
            let died = stand.died;
            out.push(stand);
            if died {
                break;
            }
        }
        out
    }

    /// Every stand of the kiter's over `seeds` floors at `depth`.
    fn kiter(class: items::Class, depth: u32, seeds: u64) -> Vec<Stand> {
        (1..=seeds)
            .flat_map(|seed| kiter_stands(class, seed, depth, 5))
            .collect()
    }

    /// Every stand of the brawler's (see [`stands_of`]) likewise.
    fn brawler(class: items::Class, depth: u32, seeds: u64) -> Vec<Stand> {
        (1..=seeds)
            .flat_map(|seed| stands_of(class, seed, depth, 5, true))
            .collect()
    }

    #[test]
    #[ignore = "prints what holding attack and backing away costs; run it by name with --ignored --nocapture"]
    fn the_kiter_report() {
        println!(
            "{:>9} {:>5} {:>6} {:>9} {:>9} {:>6} {:>6} {:>8}",
            "class", "floor", "stands", "untouched", "mean lost", "deaths", "kills", "seconds"
        );
        let players = [
            (items::Class::Ranger, false),
            (items::Class::Mage, false),
            (items::Class::Barbarian, true),
        ];
        for (class, brawl) in players {
            for depth in [1, 3, 6] {
                let stands = if brawl {
                    brawler(class, depth, 8)
                } else {
                    kiter(class, depth, 8)
                };
                let n = stands.len().max(1) as f32;
                let untouched = stands.iter().filter(|s| !s.touched).count();
                let lost = stands.iter().map(|s| s.lost).sum::<f32>() / n;
                let deaths = stands.iter().filter(|s| s.died).count();
                let kills: u32 = stands.iter().map(|s| s.kills).sum();
                let seconds = stands.iter().map(|s| s.seconds).sum::<f32>() / n;
                println!(
                    "{:>9} {depth:>5} {:>6} {:>8.0}% {:>8.0}% {deaths:>6} {kills:>6} {seconds:>8.1}",
                    format!("{class:?}"),
                    stands.len(),
                    100.0 * untouched as f32 / n,
                    100.0 * lost,
                );
            }
        }
    }

    #[test]
    fn a_boss_let_go_of_and_gone_back_to_falls_and_opens_the_way_like_any() {
        for depth in [5, 10, 15] {
            let mut world = World::new(Run::at_depth(6, depth));
            world.combat.enemies.retain(|e| e.kind.is_boss());
            world.combat.fighter.max_health = 1.0e6;
            let lair = world.combat.lair.expect("a boss floor");
            let outside = world.player.pos;
            assert!(!lair.holds(outside));
            // Close by where it waits, wherever there is room.
            let beside = [Vec2::X, Vec2::NEG_X, Vec2::Y, Vec2::NEG_Y]
                .map(|d| lair.home + d * 1.6)
                .into_iter()
                .find(|&p| {
                    lair.holds(p) && world.combat.solids().all(|(c, r)| c.distance(p) > r + 0.4)
                })
                .expect("somewhere to stand");
            let mut seen = Vec::new();
            let mut hold = |world: &mut World, at: Vec2, seconds: f32| {
                for _ in 0..ticks_for(seconds) {
                    world.player.pos = at;
                    world.combat.fighter.health = world.combat.fighter.max_health;
                    run_ticks(world, &[], 1);
                    seen.extend(world.events.iter().cloned());
                }
            };
            hold(&mut world, beside, 2.0);
            let boss = &mut world.combat.enemies[0];
            assert!(boss.is_after_the_player());
            boss.health *= 0.3;
            // Out, and it is as it was: up, and the way down shut.
            hold(&mut world, outside, 9.0);
            let boss = &world.combat.enemies[0];
            assert_eq!(
                (boss.mind, boss.health),
                (combat::Mind::Idle, boss.stats.max_health)
            );
            let told = |e: fn(&Event) -> bool| seen.iter().filter(|x| e(x)).count();
            assert_eq!(told(|e| matches!(e, Event::EnemyWithdrew { .. })), 1);
            assert_eq!(told(|e| matches!(e, Event::EnemyRestored { .. })), 1);
            assert!(world.combat.unnoticed() && world.combat.boss_alive());
            assert!(world.portal.is_none() && world.kills == 0);
            world.player = Player::new(centre(world.floor.stairs), 0.0);
            assert_eq!(world.use_key(), Used::Sealed);

            // Back to it, and it falls as any boss does.
            world.player.pos = beside;
            run_ticks(&mut world, &[], 2);
            assert!(world.combat.enemies[0].is_after_the_player());
            world.combat.enemies[0].health = 1.0;
            let mut input = InputState::default();
            for i in 0..600 {
                if !world.combat.boss_alive() {
                    break;
                }
                let to = world.combat.enemies[0].pos - world.player.pos;
                world.player.yaw = yaw_of(to);
                world.combat.fighter.health = world.combat.fighter.max_health;
                input.key(KeyCode::KeyF, i % 2 == 0);
                world.tick(&input, DT);
                input.end_tick();
            }
            assert!(!world.combat.boss_alive(), "depth {depth}");
            assert_eq!(world.kills, 1);
            assert!(!world.ground.items().is_empty());
            let portal = world.portal.expect("a slain boss leaves a portal");
            assert!(lair.holds(portal.pos));
            world.combat.enemies.clear();
            world.player = Player::new(centre(world.floor.stairs), 0.0);
            assert_eq!(world.use_key(), Used::Stairs, "depth {depth}");
        }
    }

    impl World {
        /// Pretends the mesh was uploaded, so tests can watch it go stale.
        fn upload_done_for_test(&mut self) {
            self.mesh_dirty = false;
        }
    }
}
