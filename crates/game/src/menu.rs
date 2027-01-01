//! Before a run and between runs: the characters screen, the leaderboard,
//! the race screen and the class screen, and the keeping of saves that goes
//! with them (spec 4.6, 4.7).
//!
//! The game opens on the list of saved characters, or straight on the race
//! screen if there are none. Carrying a character on reads its save;
//! starting one gives a name, picks a race and then a class, which begins a
//! new run in [Town] with a seed nobody chose and whatever coin the dead
//! have passed on. Each of those screens leads back to the one before it,
//! which is as it was left. While any is up the town stands behind it and
//! nothing ticks.
//!
//! The daily dungeon ([`crate::daily`]) goes through the same screens, from a
//! plate of its own. Its run has the day's seed, death is always the end of
//! it, and no coin is passed on to it or from it.
//!
//! A run in progress is written to its save whenever the character arrives
//! somewhere (a floor, the town), every [`AUTOSAVE_EVERY`] seconds of play,
//! on leaving for the characters screen and when the game closes. Death
//! deletes it at once, so it cannot be taken back by closing the game on
//! the death screen; the coin that passes on is banked in the store at the
//! same moment, for whoever sets out next.
//!
//! That is permadeath, which is chosen on the class screen and is on unless
//! it is turned off there. The save of a character made with it off is
//! kept when they die, and written at once as that of one who has fallen:
//! they wake in [Town] (see [`crate::revive`]), and that cannot be taken
//! back either.
//!
//! The character being played is held for as long as they are ([`Lock`]),
//! so another copy of the game cannot carry them on and save over them.

use std::mem::{Discriminant, discriminant};

use engine::{Color, InputState, KeyCode, Ui};

use crate::{
    class_ui::{self, ClassChoice, ClassInfo, ClassLayout, ClassScreen},
    daily,
    inventory_ui::{DIM_TEXT, GOLD, Rect, SELECT},
    items::Class,
    race_ui::{RaceChoice, RaceScreen},
    races::Race,
    rng::{self, Rng},
    run::Run,
    runs_ui::{self, RunsChoice, RunsScreen},
    save::{self, Held, Lock, PastRun, SaveId, Store, Summary},
    saves_ui::{self, SavesChoice, SavesScreen},
    shop_ui::TownFrame,
    sound::{Cue, SoundId, refused_cue},
    update::Word,
    update_ui::{CardChoice, UpdateCard},
    world::{Phase, World},
};

/// Seconds of play between one writing of the run's save and the next.
pub const AUTOSAVE_EVERY: f32 = 60.0;
/// Names the stream the seeds of new runs come from.
const SEED_SALT: u64 = 0xDEAD;
/// Gets the newer release the screens before a run tell of. None of them has
/// a use for it, but for a name being typed.
const UPDATE_KEY: KeyCode = KeyCode::KeyU;
/// The game's version, as the player is told it.
pub(crate) const VERSION: &str = concat!("v", env!("CARGO_PKG_VERSION"));
/// How long a screen before a run is up, in seconds, before it takes a
/// click: the second of a double click on the one before it is not for what
/// has come up under the mouse, such as a run to begin.
const CLICK_WAIT: f32 = 0.3;
/// Word of a newer release or else the version, up from the design's bottom:
/// the last line in the panel, under all that any of the screens has.
const UPDATE_UP: f32 = 27.0;

/// The seed of the run after the one that took `seed`: each is made from
/// the one before, so the first decides them all.
pub fn seed_after(seed: u64) -> u64 {
    Rng::for_floor(seed, 0, SEED_SALT).next_u64()
}

/// Which screen is up before a run.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Menu {
    /// The saved characters: carry one on, start one, delete one.
    Characters,
    /// The leaderboard: the runs that have ended, best first.
    Leaderboard,
    /// The races: who the new character is to be, by name and by race.
    Races,
    /// The classes: what they are to be.
    Classes,
}

impl Menu {
    /// The least its screen is laid out at.
    fn least(self) -> (u32, u32) {
        match self {
            Menu::Characters => saves_ui::LEAST,
            Menu::Leaderboard => runs_ui::LEAST,
            Menu::Races | Menu::Classes => class_ui::LEAST,
        }
    }
}

/// `line` as it fits across the panel of `f`, which every screen has, and
/// where it goes.
fn update_line(f: &TownFrame, line: &str) -> (String, Rect) {
    let lt = f.label();
    let text = lt.fit(line, f.status.w);
    let at = f.p(f.size.x / 2.0, f.size.y - UPDATE_UP);
    let wide = lt.width(&text);
    let r = Rect::new((at.x - wide / 2.0).round(), at.y, wide, lt.height());
    (text, r)
}

/// Draws `line` there, on the screen of `menu`.
pub(crate) fn draw_line(ui: &mut Ui, menu: Menu, color: Color, line: &str) {
    ui.at_least(menu.least(), |ui| {
        let f = TownFrame::new(ui.width(), ui.height());
        let (text, r) = update_line(&f, line);
        f.label().draw(ui, r.x, r.y, color, &text);
    });
}

/// Says over the screen of `menu` that it is for the daily dungeon of `day`:
/// at its top right, where the class screen tells of coin passed on.
pub(crate) fn draw_day(ui: &mut Ui, menu: Menu, day: u32) {
    ui.at_least(menu.least(), |ui| {
        let l = ClassLayout::new(ui.width(), ui.height());
        let r = l.note_rect(&daily::line(day));
        l.label().draw(ui, r.x, r.y, GOLD, &daily::line(day));
    });
}

/// What lasts from one run to the next while the game is open: the saves,
/// which of them the run being played is kept in, and the screens before a
/// run.
#[derive(Debug)]
pub struct Session {
    /// The saved characters and the coin passed on. In memory only unless
    /// the game opens the player's own.
    pub saves: Store,
    /// The save the run being played is kept in. `None` while there is no
    /// run to keep: before one starts, after its character has died, or
    /// because nobody asked for it to be kept (tests, the headless modes).
    pub slot: Option<SaveId>,
    /// What keeps other copies of the game off the character in the slot,
    /// if they could be kept off.
    lock: Option<Lock>,
    /// The screen that is up, if one is. The world behind it is scenery.
    pub menu: Option<Menu>,
    /// Seconds until it takes a click.
    click_wait: f32,
    pub characters: SavesScreen,
    pub leaderboard: RunsScreen,
    pub races: RaceScreen,
    pub classes: ClassScreen,
    /// The saved characters as last read, in listing order: what the
    /// characters screen shows.
    pub listing: Vec<Summary>,
    /// The past runs as last read, best first: what the leaderboard shows.
    pub past_runs: Vec<PastRun>,
    /// The seed the next new run takes. Each is made from the one before,
    /// so the first decides them all.
    pub next_seed: u64,
    /// Word of a newer release. Idle unless the game opens it.
    pub updates: crate::update::Updater,
    /// The card that tells of it, and the kind of word it told when the
    /// player put it away: any other kind brings it back up.
    card: UpdateCard,
    card_away: Option<Discriminant<Word>>,
    /// Seconds of play since the run was last saved.
    since_save: f32,
    /// A save has failed and the player has been told: not again until one
    /// works.
    save_failed: bool,
}

impl Default for Session {
    fn default() -> Self {
        Self {
            saves: Store::default(),
            slot: None,
            lock: None,
            menu: None,
            click_wait: 0.0,
            characters: SavesScreen::new(),
            leaderboard: RunsScreen::new(),
            races: RaceScreen::new(),
            classes: ClassScreen::new(),
            listing: Vec::new(),
            past_runs: Vec::new(),
            next_seed: 1,
            updates: crate::update::Updater::default(),
            card: UpdateCard::default(),
            card_away: None,
            since_save: 0.0,
            save_failed: false,
        }
    }
}

impl Session {
    /// Puts up the screen of `menu`.
    fn put_up(&mut self, menu: Menu) {
        // The daily dungeon is asked for from the characters, each time.
        if menu == Menu::Characters {
            self.classes.daily = None;
        }
        self.menu = Some(menu);
        self.click_wait = CLICK_WAIT;
    }

    /// The word of a newer release there is to tell, which waits while a name
    /// is being typed: its card and its key would take the letters.
    fn word(&self) -> Option<Word> {
        let typing = self.menu == Some(Menu::Races) && self.races.typing();
        self.updates.word().filter(|_| !typing)
    }

    /// The run is no longer kept, and its character is let go of.
    fn let_go(&mut self) {
        self.slot = None;
        self.lock = None;
    }
}

/// What the player is told of a character another copy of the game has.
pub(crate) fn played_elsewhere(who: &str) -> String {
    format!("{who} is being played in another window")
}

impl World {
    /// The town with nobody's run in it: what stands behind the screens.
    pub(crate) fn backdrop() -> World {
        let mut world = World::with_class(Run::at_depth(0, 1), Class::ALL[0]);
        world.enter_town(1);
        world
    }

    /// Puts `next` in this world's place, keeping what belongs to the game
    /// and not to a run: what is on the GPU, the sound, the settings, the
    /// clock, and the [`Session`].
    fn become_world(&mut self, mut next: World) {
        next.take_fittings(self);
        *self = next;
    }

    /// The seed for a new run, and the next one made ready after it.
    fn take_seed(&mut self) -> u64 {
        let seed = self.session.next_seed;
        self.session.next_seed = seed_after(seed);
        seed
    }

    /// What the class screen is told: the coin waiting to be set out with,
    /// if it is, and the race picked.
    pub fn class_info(&self) -> ClassInfo {
        ClassInfo {
            carried: match self.session.classes.daily {
                Some(_) => 0,
                None => self.session.saves.carried(),
            },
            race: self.session.races.selected(),
        }
    }

    /// Opens the game: the characters screen if there is a character
    /// saved, else the race screen. Whatever world this was is scenery
    /// from here on.
    pub fn open_front(&mut self) {
        self.session.let_go();
        self.session.listing = self.session.saves.list();
        self.session.characters.opened(None);
        let seed = self.session.next_seed;
        self.session.races.next_character(seed);
        self.session.put_up(if self.session.listing.is_empty() {
            Menu::Races
        } else {
            Menu::Characters
        });
    }

    /// Leaves the run for the characters screen: the run is saved and put
    /// away, and the town stands behind the list.
    pub fn open_characters(&mut self) {
        self.save_now();
        let played = self.session.slot.clone();
        self.become_world(World::backdrop());
        self.session.let_go();
        self.session.listing = self.session.saves.list();
        self.session.characters.opened(played);
        self.session.put_up(Menu::Characters);
    }

    /// Puts up the race screen after a death, it and the class screen after
    /// it filled in with all that the character that fell was: they were
    /// that, and may well be again.
    pub(crate) fn open_races_after_death(&mut self) {
        self.save_now();
        let fallen = &self.character;
        self.session.races.fill(&fallen.name, fallen.race);
        let (class, run_trait, specialty) = (fallen.class, fallen.run_trait, fallen.specialty);
        self.become_world(World::backdrop());
        self.session.let_go();
        self.session.classes.select(class);
        self.session.classes.select_trait(class, run_trait);
        if let Some(weapon) = specialty {
            self.session.classes.select_specialty(class, weapon);
        }
        self.session.characters.opened(None);
        self.session.put_up(Menu::Races);
    }

    /// Goes back to the characters screen from one it led to, its choice
    /// where it was left.
    fn back_to_characters(&mut self) {
        self.session.listing = self.session.saves.list();
        self.session.put_up(Menu::Characters);
    }

    /// One tick with a screen up before a run: the screen alone.
    pub(crate) fn tick_menu(&mut self, input: &InputState, dt: f32) {
        self.time += dt;
        self.player.prev_pos = self.player.pos;
        if self.session.updates.poll() {
            self.pause.quit = true;
            // Nothing chosen just now may begin a run and take that back.
            return;
        }
        // As the day stands when the run begins, and not before.
        if let Some(day) = &mut self.session.classes.daily {
            *day = daily::today();
        }
        let masked = (self.session.click_wait > 0.0).then(|| {
            let mut input = input.clone();
            input.release_mouse_buttons();
            input
        });
        let input = masked.as_ref().unwrap_or(input);
        self.session.click_wait -= dt;
        if let Some(word) = self.session.word() {
            let session = &mut self.session;
            if session.card_away != Some(discriminant(&word)) {
                // The card has all the keys and clicks while it is up.
                let choice = session.card.update(&word, input, dt);
                self.touched = choice.map(|_| Cue::new(SoundId::UiPress));
                match choice {
                    Some(CardChoice::Install) => session.updates.press(),
                    Some(CardChoice::Later) => session.card_away = Some(discriminant(&word)),
                    None => {}
                }
                return;
            }
            if input.was_pressed(UPDATE_KEY) {
                session.updates.press();
                session.card_away = None;
                self.touched = Some(Cue::new(SoundId::UiPress));
                return;
            }
        }
        match self.session.menu {
            None => {}
            // The settings, over the characters.
            Some(_) if self.pause.open => {
                self.tick_pause(input, dt);
                if !self.pause.open {
                    self.session.click_wait = CLICK_WAIT;
                }
            }
            Some(Menu::Characters) => {
                let session = &mut self.session;
                let choice = session.characters.update(&session.listing, input, dt);
                match choice {
                    Some(SavesChoice::Continue(id)) => {
                        if let Err(said) = self.resume(&id) {
                            self.touched = Some(refused_cue());
                            self.session.listing = self.session.saves.list();
                            self.session.characters.opened(Some(id));
                            self.session.characters.tell(said);
                        }
                    }
                    Some(SavesChoice::New) => session.put_up(Menu::Races),
                    Some(SavesChoice::Daily) => {
                        session.classes.daily = Some(daily::today());
                        session.put_up(Menu::Races);
                    }
                    Some(SavesChoice::Leaderboard) => {
                        session.past_runs = session.saves.past_runs();
                        session.leaderboard.opened();
                        session.put_up(Menu::Leaderboard);
                    }
                    Some(SavesChoice::Settings) => {
                        self.pause.show_settings();
                        self.session.click_wait = CLICK_WAIT;
                    }
                    Some(SavesChoice::Delete(id)) => {
                        let who = self.name_of(&id);
                        let said = match self.session.saves.hold(&id) {
                            Err(Held) => played_elsewhere(&who),
                            Ok(_lock) => match self.session.saves.delete(&id) {
                                Ok(()) => format!("{who} is gone"),
                                Err(e) => {
                                    eprintln!("could not delete the save {}: {e}", id.0);
                                    format!("{who}'s save could not be deleted")
                                }
                            },
                        };
                        self.session.listing = self.session.saves.list();
                        self.session.characters.tell(said);
                    }
                    Some(SavesChoice::Quit) => self.pause.quit = true,
                    None => {}
                }
            }
            Some(Menu::Leaderboard) => {
                let session = &mut self.session;
                match session.leaderboard.update(&session.past_runs, input) {
                    Some(RunsChoice::Back) => self.back_to_characters(),
                    None => {}
                }
            }
            Some(Menu::Races) => match self.session.races.update(input) {
                Some(RaceChoice::Next) => self.session.put_up(Menu::Classes),
                Some(RaceChoice::Back) => self.back_to_characters(),
                None => {}
            },
            Some(Menu::Classes) => match self.session.classes.update(input) {
                Some(ClassChoice::Picked(class)) => {
                    let name = self.session.races.name().to_string();
                    let race = self.session.races.selected();
                    let run_trait = self.session.classes.run_trait(class);
                    let specialty = self.session.classes.specialty(class);
                    let permadeath = self.session.classes.permadeath();
                    self.begin_as(&name, race, class, run_trait, specialty, permadeath);
                }
                Some(ClassChoice::Back) => self.session.put_up(Menu::Races),
                None => {}
            },
        }
    }

    /// The name of the listed character saved under `id`.
    fn name_of(&self, id: &SaveId) -> String {
        self.session
            .listing
            .iter()
            .find(|s| &s.id == id)
            .map_or_else(|| "That character".to_string(), |s| s.name.clone())
    }

    /// Draws the screen that is up before a run, alone: no HUD under it, and
    /// the settings over it while they are open. Word of a newer release goes
    /// over whichever it is: on its card, or in a line once that is put away,
    /// where the version is otherwise.
    pub(crate) fn draw_menu(&self, ui: &mut Ui, menu: Menu) {
        match menu {
            Menu::Characters => {
                self.session
                    .characters
                    .draw(ui, &self.session.listing, save::now());
            }
            Menu::Leaderboard => {
                self.session
                    .leaderboard
                    .draw(ui, &self.session.past_runs, save::now());
            }
            Menu::Races => self.session.races.draw(ui),
            Menu::Classes => self.session.classes.draw(ui, &self.class_info()),
        }
        if let Some(day) = self.session.classes.daily {
            draw_day(ui, menu, day);
        }
        let away = |w: &Word| self.session.card_away == Some(discriminant(w));
        let (told, card) = match self.session.word() {
            Some(word) if away(&word) => (Some(word), None),
            card => (None, card),
        };
        match told {
            Some(word) => draw_line(ui, menu, SELECT, &word.line()),
            None => draw_line(ui, menu, DIM_TEXT, VERSION),
        }
        if self.pause.open {
            self.pause.draw(ui, &self.prefs.values);
        }
        if let Some(word) = card {
            self.session.card.draw(ui, &word);
        }
    }

    /// Starts a new character of `class` on a new run: in [Town], with a
    /// seed of its own, the coin the dead passed on in its purse, and a
    /// save of its own from the first moment.
    #[cfg(test)]
    pub fn begin(&mut self, class: Class) {
        self.begin_with(class, None, None);
    }

    /// As [`World::begin`], with `run_trait` picked for the run and
    /// `specialty` as the weapon to specialise in, for a class that does.
    #[cfg(test)]
    pub fn begin_with(
        &mut self,
        class: Class,
        run_trait: Option<crate::traits::Trait>,
        specialty: Option<crate::items::WeaponKind>,
    ) {
        self.begin_as("", Race::Human, class, run_trait, specialty, true);
    }

    /// As [`World::begin_with`], for one called `name` (or by a name drawn
    /// for them, if it is empty) of `race`, with death the end of the
    /// character or not, as `permadeath` says
    /// ([`crate::items::Character::permadeath`]); in the daily dungeon, if
    /// that is what the class screen is up for.
    pub fn begin_as(
        &mut self,
        name: &str,
        race: Race,
        class: Class,
        run_trait: Option<crate::traits::Trait>,
        specialty: Option<crate::items::WeaponKind>,
        permadeath: bool,
    ) {
        let daily = self.session.classes.daily.take();
        let seed = daily.map_or_else(|| self.take_seed(), daily::seed);
        let run = Run::at_depth(seed, 1);
        self.become_world(World::with_specialty(run, class, run_trait, specialty));
        self.character.permadeath = permadeath || daily.is_some();
        self.daily = daily;
        self.be(name, race);
        self.enter_town(1);
        self.adopt();
    }

    /// Makes the run this world holds one that is kept: it takes whatever
    /// coin was passed on, unless it is a daily dungeon's, gets a save of its
    /// own, and is written to it. The name is theirs, and the next character
    /// is offered another.
    /// (A run begun from the class screen, or one the command line asked
    /// for outright.)
    pub fn adopt(&mut self) {
        let carried = match self.daily {
            Some(_) => 0,
            None => self.session.saves.take_carried(),
        };
        self.character.currency = self.character.currency.saturating_add(carried);
        let (id, lock) = self
            .session
            .saves
            .new_id(self.character.class, self.run.seed);
        self.session.slot = Some(id);
        self.session.lock = lock;
        self.session.menu = None;
        // A daily dungeon leaves that seed for the next run: its names would
        // come again.
        let seed = match self.daily {
            Some(_) => rng::fresh_seed(),
            None => self.session.next_seed,
        };
        self.session.races.next_character(seed);
        // The click or key that chose is not the new character's to act on.
        self.pause.hide();
        if carried > 0 {
            self.notify(format!("{carried} coin passed on to you"));
        }
        self.save_now();
    }

    /// Carries on with the character saved under `id`. An error, with what
    /// to tell the player, if another copy of the game has them or their
    /// save cannot be read; nothing changes then.
    pub fn resume(&mut self, id: &SaveId) -> Result<(), String> {
        let who = self.name_of(id);
        let saves = &self.session.saves;
        // Held before it is read: another copy may just have saved it.
        let lock = saves.hold(id).map_err(|Held| played_elsewhere(&who))?;
        let save = saves.load(id).map_err(|why| {
            eprintln!("could not carry on with the save {}: {why}", id.0);
            if saves.has(id) {
                format!("{who}'s save cannot be read")
            } else {
                format!("{who} is gone")
            }
        })?;
        self.become_world(World::from_save(&save));
        self.session.slot = Some(id.clone());
        self.session.lock = lock;
        self.session.menu = None;
        self.session.since_save = 0.0;
        self.pause.hide();
        Ok(())
    }

    /// Writes the run to its save, if it is one that is kept and its
    /// character lives, or has fallen and death is not the end of them. A
    /// failure is reported on stderr and, once, to the player; play goes
    /// on. The save of one death is the end of is deleted; if it will not
    /// go (another program has it open), the slot is kept to try again.
    pub fn save_now(&mut self) {
        self.session.since_save = 0.0;
        if self.session.menu.is_some() {
            return;
        }
        let Some(id) = self.session.slot.clone() else {
            return;
        };
        let Some(save) = self.to_save(save::now()) else {
            match self.session.saves.delete(&id) {
                Ok(()) => self.session.let_go(),
                Err(e) => eprintln!("could not delete the save {}: {e}", id.0),
            }
            return;
        };
        match self.session.saves.save(&id, &save) {
            Ok(()) => self.session.save_failed = false,
            Err(e) => {
                eprintln!("could not save the game: {e}");
                if !std::mem::replace(&mut self.session.save_failed, true) {
                    self.notify("The game could not be saved");
                }
            }
        }
    }

    /// Counts the time played, and towards the next autosave, which is made
    /// when it is due.
    pub(crate) fn tick_autosave(&mut self, dt: f32) {
        if self.phase != Phase::Playing {
            return;
        }
        self.played += f64::from(dt);
        self.session.since_save += dt;
        if self.session.since_save >= AUTOSAVE_EVERY {
            self.save_now();
        }
    }

    /// The coin this character's death passes on to whoever sets out next.
    pub(crate) fn passes_on(&self) -> u64 {
        match self.daily {
            Some(_) => 0,
            None => crate::purse::carry_over(self.character.currency),
        }
    }

    /// The character has died, and with permadeath that is the end of
    /// them: the run is recorded, if it is one that is kept, their save is
    /// deleted, for good, and the share of their coin that passes on is
    /// banked for whoever sets out next (spec 3, 4.7).
    pub(crate) fn mourn(&mut self) {
        // Before the save goes: a game stopped between the two loses nothing.
        if let Some(id) = self.session.slot.clone() {
            let run = self.past_run(save::now());
            if let Err(e) = self.session.saves.record(&id, &run) {
                eprintln!("could not record the run: {e}");
            }
        }
        self.save_now();
        let carried = self.passes_on();
        if let Err(e) = self.session.saves.pass_on(carried) {
            eprintln!("could not keep the coin passed on: {e}");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{items::Slot, save::Where, town::Role};
    use engine::ui::fitted;

    const DT: f32 = 1.0 / 60.0;

    /// Runs `ticks` ticks with `keys` held, as the engine does: a key
    /// counts as newly pressed only on the first.
    fn ticks(world: &mut World, keys: &[KeyCode], n: u32) {
        let mut input = InputState::default();
        for &k in keys {
            input.key(k, true);
        }
        for _ in 0..n {
            world.tick(&input, DT);
            input.end_tick();
        }
    }

    /// A game just opened with nothing saved, its first seed `seed`.
    fn opened(seed: u64) -> World {
        let mut world = World::backdrop();
        world.session.next_seed = seed;
        world.open_front();
        world
    }

    /// The one save there is, as the list has it.
    fn only_save(world: &World) -> Summary {
        let listed = world.session.saves.list();
        assert_eq!(listed.len(), 1, "{listed:?}");
        listed[0].clone()
    }

    #[test]
    fn with_nothing_saved_the_game_opens_on_the_races() {
        let world = opened(5);
        assert_eq!(world.session.menu, Some(Menu::Races));
        assert!(world.town.is_some(), "the town stands behind it");
        assert_eq!(world.session.slot, None);
        assert!(world.session.saves.list().is_empty());
    }

    #[test]
    fn nothing_moves_behind_a_menu() {
        let mut world = opened(5);
        let before = (world.player.pos, world.player.yaw, world.on_floor_for);
        ticks(&mut world, &[KeyCode::KeyW], 30);
        ticks(&mut world, &[KeyCode::KeyF], 30);
        assert_eq!(
            (world.player.pos, world.player.yaw, world.on_floor_for),
            before
        );
        assert_eq!(world.session.menu, Some(Menu::Races));
        assert!(!world.pause.open, "escape is the screen's, not the pause's");
    }

    #[test]
    fn picking_a_class_begins_a_run_in_town_that_is_kept_at_once() {
        for class in Class::ALL {
            let mut world = opened(41);
            world.begin(class);
            assert_eq!(world.session.menu, None);
            assert_eq!(world.character.class, class);
            assert_eq!(world.run.seed, 41, "the first run takes the first seed");
            assert!(world.town.is_some(), "a run starts in town");
            assert!(
                world.character.inventory.equipped(Slot::MainHand).is_some(),
                "with its kit"
            );
            let saved = only_save(&world);
            assert_eq!(world.session.slot.as_ref(), Some(&saved.id));
            assert_eq!((saved.class, saved.level), (class, 1));
            assert_eq!(saved.at, Where::Town { leads_to: 1 });
            assert_eq!(saved.name, world.character.name);
        }
    }

    #[test]
    fn each_new_run_has_a_seed_of_its_own() {
        let mut world = opened(41);
        world.begin(Class::Mage);
        let first = world.run.seed;
        world.open_characters();
        world.begin(Class::Mage);
        let second = world.run.seed;
        world.open_characters();
        world.begin(Class::Ranger);
        let third = world.run.seed;
        assert!(first != second && second != third && first != third);
        // And the same game opened on another seed gives other runs.
        let mut other = opened(42);
        other.begin(Class::Mage);
        other.open_characters();
        other.begin(Class::Mage);
        assert_ne!(other.run.seed, second);
        // Three characters, each kept apart.
        assert_eq!(world.session.saves.list().len(), 3);
    }

    #[test]
    fn leaving_for_the_characters_screen_saves_the_run_and_puts_it_away() {
        let mut world = opened(9);
        world.begin(Class::Barbarian);
        world.character.currency = 77;
        let id = world.session.slot.clone().unwrap();
        world.open_characters();
        assert_eq!(world.session.menu, Some(Menu::Characters));
        assert_eq!(world.session.slot, None, "the scenery is nobody's run");
        assert_eq!(world.session.listing.len(), 1);
        assert_eq!(world.session.listing[0].currency, 77);
        // The scenery is never written over the save.
        world.character.currency = 5;
        world.save_now();
        assert_eq!(only_save(&world).currency, 77);
        // And carrying on gives the run back.
        world.resume(&id).unwrap();
        assert_eq!(world.session.menu, None);
        assert_eq!(world.session.slot, Some(id));
        assert_eq!(world.character.currency, 77);
        assert_eq!(world.run.seed, 9);
    }

    #[test]
    fn several_characters_wait_alongside_each_other() {
        let mut world = opened(100);
        world.begin(Class::Mage);
        world.gain_xp(500);
        let mage = world.session.slot.clone().unwrap();
        let mage_level = world.character.level;
        assert!(mage_level > 1);
        world.open_characters();
        world.begin(Class::Barbarian);
        let barbarian = world.session.slot.clone().unwrap();
        world.character.currency = 300;
        world.open_characters();
        assert_ne!(mage, barbarian);
        // Listed by class: the barbarian before the mage.
        let listed: Vec<_> = world.session.listing.iter().map(|s| s.class).collect();
        assert_eq!(listed, [Class::Barbarian, Class::Mage]);
        // Each comes back as it was left, whichever is played between.
        world.resume(&mage).unwrap();
        assert_eq!(
            (world.character.class, world.character.level),
            (Class::Mage, mage_level)
        );
        assert_eq!(world.character.currency, 0);
        world.open_characters();
        world.resume(&barbarian).unwrap();
        assert_eq!(world.character.class, Class::Barbarian);
        assert_eq!(world.character.currency, 300);
        assert_eq!(world.session.saves.list().len(), 2);
    }

    #[test]
    fn arriving_somewhere_saves_the_run() {
        let mut world = opened(3);
        world.begin(Class::Ranger);
        assert_eq!(only_save(&world).at, Where::Town { leads_to: 1 });
        // Through the town's portal to the first floor.
        let portal = world.portal.expect("the town has a portal").pos;
        world.player.pos = portal + engine::glam::Vec2::new(0.0, 0.8);
        world.player.prev_pos = world.player.pos;
        ticks(&mut world, &[crate::world::USE_KEY], 1);
        ticks(&mut world, &[], 60);
        assert!(world.town.is_none());
        assert_eq!(only_save(&world).at, Where::Floor { depth: 1 });
        // Down the stairs to the second.
        world.combat.enemies.clear();
        let stairs = world.floor.stairs;
        world.player.pos = engine::glam::Vec2::new(stairs.0 as f32 + 0.5, stairs.1 as f32 + 0.5);
        world.player.prev_pos = world.player.pos;
        ticks(&mut world, &[crate::world::USE_KEY], 1);
        ticks(&mut world, &[], 60);
        assert_eq!(world.run.depth, 2);
        assert_eq!(only_save(&world).at, Where::Floor { depth: 2 });
    }

    #[test]
    fn play_is_saved_every_so_often() {
        let mut world = opened(3);
        world.begin(Class::Barbarian);
        ticks(&mut world, &[], 60);
        world.character.currency = 42;
        let almost = (AUTOSAVE_EVERY / DT) as u32 - 120;
        ticks(&mut world, &[], almost);
        assert_eq!(only_save(&world).currency, 0, "not yet");
        ticks(&mut world, &[], 180);
        assert_eq!(only_save(&world).currency, 42);
    }

    #[test]
    fn the_pause_screens_main_menu_leaves_for_the_characters() {
        let mut world = opened(3);
        world.begin(Class::Barbarian);
        ticks(&mut world, &[], 60);
        world.character.currency = 9;
        ticks(&mut world, &[KeyCode::Escape], 1);
        assert!(world.pause.open);
        world.pause.leave = true;
        ticks(&mut world, &[], 1);
        assert!(!world.pause.open && !world.pause.leave);
        assert_eq!(world.session.menu, Some(Menu::Characters));
        assert_eq!(only_save(&world).currency, 9);
    }

    /// A tick with a click at `at`.
    fn click(world: &mut World, at: engine::glam::Vec2) {
        let mut input = InputState::default();
        input.set_cursor_pos(Some(at));
        input.mouse_button(engine::MouseButton::Left, true);
        world.tick(&input, DT);
    }

    #[test]
    fn the_settings_open_from_the_characters_screen_and_are_kept() {
        let dir = scratch_dir("settings");
        let path = dir.join("settings.cfg");
        let mut world = opened_on(Menu::Characters);
        world.prefs = crate::settings::Prefs::at(path.clone());
        let mage = only_save(&world);
        world.draw_ui(&mut Ui::new(1280, 720));
        ticks(&mut world, &[], 30);
        let plate = saves_ui::SavesLayout::new(1280, 720).settings.center();
        click(&mut world, plate);
        assert!(world.pause.open && world.session.menu == Some(Menu::Characters));
        // The second of a double click is not for the row come up under it.
        let before = (world.pause.selected(), world.prefs.values);
        click(&mut world, plate);
        assert_eq!((world.pause.selected(), world.prefs.values), before);
        assert!(world.pause.open && !world.pause.quit);
        // A change is written as it is made, as from the pause screen.
        ticks(&mut world, &[KeyCode::ArrowRight], 1);
        let fps = world.prefs.values.fps;
        assert_ne!(fps, before.1.fps);
        assert_eq!(crate::settings::load(&path).fps, fps);
        world.draw_ui(&mut Ui::new(1280, 720));
        // Escape goes back to the characters, and there does nothing.
        ticks(&mut world, &[KeyCode::Escape], 5);
        assert!(!world.pause.open);
        assert_eq!(world.session.menu, Some(Menu::Characters));
        assert_eq!(
            world.session.characters.selected(),
            saves_ui::Pick::Settings
        );
        // Quit from there with a slider held: nothing is lost.
        world.pause.show_settings();
        for _ in 0..4 {
            ticks(&mut world, &[KeyCode::ArrowDown], 1);
        }
        ticks(&mut world, &[KeyCode::ArrowLeft], 40);
        world.pause.quit = true;
        assert!(engine::Game::wants_quit(&world));
        engine::Game::closing(&mut world);
        let volume = world.prefs.values.volume;
        assert!(volume < 90, "{volume}");
        assert_eq!(crate::settings::load(&path).volume, volume);
        assert_eq!(only_save(&world), mage);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn the_leaderboard_opens_from_its_plate_reads_the_store_and_leads_back_to_it() {
        use saves_ui::Pick;
        for by_mouse in [false, true] {
            let mut world = opened_on(Menu::Characters);
            world.draw_ui(&mut Ui::new(1280, 720));
            ticks(&mut world, &[], 30);
            // One in the store, and others left from a reading before.
            let run = save::past_samples().remove(1);
            let id = SaveId("gone".to_string());
            world.session.saves.record(&id, &run).unwrap();
            world.session.past_runs = save::past_samples();
            if by_mouse {
                let l = saves_ui::SavesLayout::new(1280, 720);
                click(&mut world, l.leaderboard.center());
            } else {
                // Past the one character, New character and Daily dungeon.
                for _ in 0..3 {
                    ticks(&mut world, &[KeyCode::ArrowDown], 1);
                }
                ticks(&mut world, &[KeyCode::Enter], 1);
            }
            assert_eq!(world.session.menu, Some(Menu::Leaderboard));
            assert_eq!(world.session.past_runs, [run]);
            world.draw_ui(&mut Ui::new(1280, 720));
            // Back on its plate, not on the character last played.
            ticks(&mut world, &[KeyCode::Escape], 1);
            ticks(&mut world, &[], 1);
            assert_eq!(world.session.menu, Some(Menu::Characters));
            assert_eq!(world.session.characters.selected(), Pick::Leaderboard);
        }
    }

    #[test]
    fn a_run_left_is_the_one_enter_carries_on_whatever_the_order() {
        let mut world = opened(100);
        for _ in 0..3 {
            world.begin(Class::Mage);
            world.open_characters();
        }
        let ids: Vec<SaveId> = world.session.listing.iter().map(|s| s.id.clone()).collect();
        for id in ids.iter().chain(&ids) {
            // A level gained puts them elsewhere in the list.
            world.resume(id).unwrap();
            world.gain_xp(700);
            world.open_characters();
            ticks(&mut world, &[KeyCode::Enter], 1);
            assert_eq!(world.session.slot.as_ref(), Some(id));
        }
        // After a death, Escape from the races leads to one who is left.
        world.die();
        ticks(&mut world, &[], 70);
        ticks(&mut world, &[KeyCode::Enter], 1);
        assert_eq!(world.session.menu, Some(Menu::Races));
        ticks(&mut world, &[KeyCode::Escape], 1);
        ticks(&mut world, &[], 1);
        let last = saves_ui::last_played(&world.session.listing).unwrap();
        assert_eq!(
            world.session.characters.selected(),
            saves_ui::Pick::Save(last)
        );
    }

    #[test]
    fn a_click_leads_on_from_the_death_screen_once_its_pause_is_over() {
        for permadeath in [true, false] {
            let mut world = opened(8);
            world.begin_as("", Race::Human, Class::Mage, None, None, permadeath);
            ticks(&mut world, &[], 60);
            world.combat.fighter.health = 0.0;
            world.die();
            click(&mut world, engine::glam::Vec2::ZERO);
            assert!(matches!(world.phase, Phase::Dead { .. }), "too soon");
            ticks(&mut world, &[], 70);
            click(&mut world, engine::glam::Vec2::ZERO);
            assert!(!matches!(world.phase, Phase::Dead { .. }));
            let up = permadeath.then_some(Menu::Races);
            assert_eq!(world.session.menu, up);
        }
    }

    #[test]
    fn a_death_that_is_not_the_end_keeps_the_save_and_cannot_be_taken_back() {
        let mut world = opened(8);
        world.begin_as("", Race::Human, Class::Mage, None, None, false);
        assert!(!only_save(&world).permadeath);
        // Down onto the first floor, with coin and something found.
        world.leave_town();
        ticks(&mut world, &[], 60);
        world.character.currency = 1000;
        world.save_now();
        assert_eq!(only_save(&world).currency, 1000);
        let id = world.session.slot.clone().expect("a kept run");
        let carried: Vec<u32> = world
            .character
            .inventory
            .items()
            .map(|(_, item)| item.id.0)
            .collect();

        // Killed where they stand: the save is there still, and already
        // that of one who has fallen with nothing in their purse.
        world.combat.fighter.health = 0.0;
        world.die();
        assert!(matches!(world.phase, Phase::Dead { .. }));
        assert_eq!(world.session.slot, Some(id.clone()));
        assert_eq!(only_save(&world).currency, 0);
        assert_eq!(world.session.saves.carried(), 0, "nothing is passed on");
        let kept = world.session.saves.load(&id).expect("it reads");
        assert!(kept.fallen && !kept.character.permadeath);

        // The game shut on the death screen and opened again: carried on,
        // they are in town, whole and poorer, the way back open.
        world.save_now();
        world.open_front();
        assert_eq!(world.session.menu, Some(Menu::Characters));
        world.resume(&id).expect("it reads");
        assert!(world.town.is_some() && world.parked.is_some());
        assert!(!world.combat.fighter.is_dead());
        assert_eq!(world.character.currency, 0);
        assert!(
            !world.character.permadeath,
            "and death is still not the end"
        );
        let now: Vec<u32> = world
            .character
            .inventory
            .items()
            .map(|(_, item)| item.id.0)
            .collect();
        assert_eq!(now, carried);
        assert_eq!(world.run.depth, 1);

        // Saved in town, they wait there as anyone away on a visit does.
        world.save_now();
        assert_eq!(only_save(&world).at, Where::Visit { depth: 1 });
        let kept = world.session.saves.load(&id).expect("it reads");
        assert!(!kept.fallen);
    }

    #[test]
    fn only_play_counts_as_time_played() {
        let mut world = opened(5);
        ticks(&mut world, &[], 60);
        assert_eq!(world.played, 0.0, "a menu is up");
        world.begin(Class::Mage);
        ticks(&mut world, &[], 60);
        assert!(
            (world.played - 1.0).abs() < 1e-3,
            "in town, {}",
            world.played
        );
        let played = world.played;
        ticks(&mut world, &[KeyCode::Escape], 60);
        assert!(world.pause.open);
        assert_eq!(world.played, played, "paused");
    }

    #[test]
    fn death_deletes_the_save_and_banks_the_coin_for_the_next_character() {
        let mut world = opened(8);
        world.begin(Class::Mage);
        ticks(&mut world, &[], 60);
        world.character.currency = 1000;
        world.save_now();
        assert_eq!(only_save(&world).currency, 1000);

        // Killed where they stand.
        world.combat.fighter.health = 0.0;
        world.die();
        assert!(matches!(world.phase, Phase::Dead { .. }));
        assert!(
            world.session.saves.list().is_empty(),
            "gone the moment they died"
        );
        assert_eq!(world.session.slot, None);
        assert_eq!(world.session.saves.carried(), 50);
        // Nothing the dead do brings it back.
        world.save_now();
        ticks(&mut world, &[], (AUTOSAVE_EVERY / DT) as u32 + 60);
        assert!(world.session.saves.list().is_empty());

        // Enter on the death screen leads to the races, and Enter there to
        // the classes, the fallen one's picked; there it sets out with the
        // coin.
        ticks(&mut world, &[KeyCode::Enter], 2);
        assert_eq!(world.session.menu, Some(Menu::Races), "one press, one step");
        ticks(&mut world, &[KeyCode::Enter], 2);
        assert_eq!(world.session.menu, Some(Menu::Classes));
        assert_eq!(world.session.classes.selected(), Class::Mage);
        assert_eq!(world.class_info().carried, 50);
        world.begin(Class::Barbarian);
        assert_eq!(world.character.currency, 50);
        assert_eq!(world.character.class, Class::Barbarian);
        assert_eq!(world.session.saves.carried(), 0, "taken, once");
        assert_eq!(only_save(&world).currency, 50);
        assert!(matches!(world.phase, Phase::Playing));
        assert_eq!(world.kills, 0);
    }

    /// A tap of `key`.
    fn tap(world: &mut World, key: KeyCode) {
        ticks(world, &[key], 1);
        ticks(world, &[], 1);
    }

    /// From the characters screen to the race screen by `plate`.
    fn by_plate(world: &mut World, plate: saves_ui::Pick) {
        let list = world.session.listing.len() + 5;
        for _ in 0..list {
            if world.session.characters.selected() == plate {
                break;
            }
            tap(world, KeyCode::ArrowDown);
        }
        assert_eq!(world.session.characters.selected(), plate);
        tap(world, KeyCode::Enter);
        assert_eq!(world.session.menu, Some(Menu::Races));
    }

    #[test]
    fn the_daily_plate_leads_by_the_same_screens_to_a_run_of_the_day() {
        for by_mouse in [false, true] {
            let mut world = opened_on(Menu::Characters);
            world.session.saves.pass_on(50).unwrap();
            let next_seed = world.session.next_seed;
            world.session.classes.set_permadeath(false);
            world.draw_ui(&mut Ui::new(1280, 720));
            ticks(&mut world, &[], 30);
            if by_mouse {
                let l = saves_ui::SavesLayout::new(1280, 720);
                click(&mut world, l.daily.center());
                assert_eq!(world.session.menu, Some(Menu::Races));
            } else {
                by_plate(&mut world, saves_ui::Pick::Daily);
            }
            world.draw_ui(&mut Ui::new(1280, 720));
            tap(&mut world, KeyCode::Enter);
            assert_eq!(world.session.menu, Some(Menu::Classes));
            assert_eq!(world.class_info().carried, 0, "no coin is promised");
            assert!(world.session.classes.permadeath());
            tap(&mut world, KeyCode::KeyP);
            assert!(world.session.classes.permadeath(), "nor can it be off");
            world.draw_ui(&mut Ui::new(1280, 720));
            // The day is that of the last moment before it begins.
            world.session.classes.daily = Some(0);
            tap(&mut world, KeyCode::Enter);
            assert_eq!(world.session.menu, None);
            let day = world.daily.expect("a daily run");
            assert!(day >= 20_819, "{day}");
            assert_eq!(world.run.seed, daily::seed(day));
            assert!(world.character.permadeath);
            assert_eq!(world.character.currency, 0);
            assert_eq!(world.session.saves.carried(), 50, "it waits still");
            assert_eq!(world.session.next_seed, next_seed);
            assert!(!world.session.classes.permadeath(), "as the player had it");
            // Listed as one, and one still when carried on another day.
            let id = world.session.slot.clone().unwrap();
            world.open_characters();
            let listed = world.session.listing.iter().find(|s| s.id == id);
            assert_eq!(listed.unwrap().daily, Some(day));
            world.resume(&id).unwrap();
            assert_eq!(world.daily, Some(day));
        }
    }

    #[test]
    fn a_daily_run_passes_no_coin_on_and_the_next_is_not_daily() {
        let mut world = opened(8);
        world.session.classes.set_permadeath(false);
        for day in [20_819, 20_820] {
            world.session.classes.daily = Some(day);
            world.begin(Class::Mage);
            world.character.currency = 1000;
            world.combat.fighter.health = 0.0;
            world.die();
            assert_eq!(world.session.saves.carried(), 0);
            let runs = world.session.saves.past_runs();
            assert_eq!(runs[0].daily, Some(day));
            ticks(&mut world, &[], 70);
            tap(&mut world, KeyCode::Enter);
            assert_eq!(world.session.menu, Some(Menu::Races));
        }
        // The race screen after the death leads to a run like any other.
        tap(&mut world, KeyCode::Enter);
        tap(&mut world, KeyCode::Enter);
        assert_eq!((world.daily, world.run.seed), (None, 8));
        assert!(!world.character.permadeath);
        assert!(only_save(&world).daily.is_none());
    }

    #[test]
    fn whoever_turns_back_from_the_daily_dungeon_sets_out_on_a_run_like_any_other() {
        use saves_ui::Pick;
        // By way of New, and by way of a death of one who was saved.
        for by_death in [false, true] {
            let mut world = opened_on(Menu::Characters);
            ticks(&mut world, &[], 30);
            let next_seed = world.session.next_seed;
            by_plate(&mut world, Pick::Daily);
            tap(&mut world, KeyCode::Enter);
            tap(&mut world, KeyCode::Escape);
            assert!(world.session.classes.daily.is_some(), "only a step back");
            tap(&mut world, KeyCode::Escape);
            assert_eq!(world.session.menu, Some(Menu::Characters));
            if by_death {
                let id = only_save(&world).id;
                world.resume(&id).unwrap();
                world.die();
                ticks(&mut world, &[], 70);
                tap(&mut world, KeyCode::Enter);
                assert_eq!(world.session.menu, Some(Menu::Races));
            } else {
                by_plate(&mut world, Pick::New);
            }
            tap(&mut world, KeyCode::Enter);
            tap(&mut world, KeyCode::Enter);
            assert_eq!((world.daily, world.run.seed), (None, next_seed));
        }
    }

    #[test]
    fn two_who_set_out_on_the_same_day_find_the_same_dungeon() {
        use crate::traits::Trait;
        // Whatever each has played before, and whatever coin is waiting.
        let begun = |first: u64, class, day| {
            let mut world = opened(first);
            for _ in 0..first {
                world.begin(Class::Barbarian);
                world.open_characters();
            }
            world.session.saves.pass_on(first).unwrap();
            world.session.classes.daily = Some(day);
            let run_trait = Trait::of(class).next();
            world.begin_as("Ulf", Race::Orc, class, run_trait, None, true);
            world
        };
        let met = |world: &World| {
            let c = &world.combat;
            format!(
                "{:?} {:?} {:?} {:?} {:?}",
                world.floor, c.enemies, c.chests, c.props, c.altars
            )
        };
        for class in Class::ALL {
            let (mut a, mut b) = (begun(0, class, 20_819), begun(3, class, 20_819));
            let town = |w: &World| {
                let town = w.town.as_ref().expect("a run begins in town");
                let stocks = [&town.stock, &town.jewels, &town.contraband];
                stocks.map(|stock| stock.items.clone())
            };
            assert_eq!(a.character, b.character, "{class:?}");
            assert_eq!(town(&a), town(&b), "{class:?}");
            for world in [&mut a, &mut b] {
                world.leave_town();
                ticks(world, &[], 1);
            }
            assert_eq!(a.run, b.run);
            assert_eq!(met(&a), met(&b), "{class:?}");
            let mut other = begun(0, class, 20_820);
            other.leave_town();
            ticks(&mut other, &[], 1);
            assert_ne!(met(&a), met(&other), "{class:?}");
        }
    }

    #[test]
    fn the_daily_line_is_clear_of_all_else_on_the_race_and_the_class_screen() {
        // The longest month there is.
        let line = daily::line(20_726);
        assert!(line.ends_with("30 September 2026"), "{line}");
        for size in WINDOWS {
            for menu in [Menu::Races, Menu::Classes] {
                let ((w, h), _) = fitted(size, menu.least());
                let l = ClassLayout::new(w, h);
                let r = l.note_rect(&line);
                assert!(l.panel.inset(5.0 * l.k()).encloses(&r), "{size:?}");
                assert!(!l.back.overlaps(&r) && r.bottom() < l.page.y);
                let wide = l.title().width("Choose a name and a race");
                let middle = l.panel.center().x;
                assert!(middle + wide / 2.0 < r.x, "{size:?}: on the heading");
            }
        }
    }

    #[test]
    fn the_dead_whose_save_would_not_go_are_deleted_once_it_will() {
        let dir =
            std::env::temp_dir().join(format!("soulink-menu-test-dead-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        for closing in [false, true] {
            let mut world = opened(8);
            world.session.saves = Store::at(dir.clone());
            world.begin(Class::Mage);
            world.character.currency = 1000;
            let id = world.session.slot.clone().unwrap();
            let file = dir.join(format!("{}.sav", id.0));
            // As if another program had the file open: a folder in its
            // place will not go either.
            let text = std::fs::read(&file).unwrap();
            std::fs::remove_file(&file).unwrap();
            std::fs::create_dir(&file).unwrap();
            world.combat.fighter.health = 0.0;
            world.die();
            std::fs::remove_dir(&file).unwrap();
            std::fs::write(&file, &text).unwrap();
            // Death cannot be undone by closing the game, nor by going on.
            if closing {
                engine::Game::closing(&mut world);
            } else {
                ticks(&mut world, &[], 70);
                ticks(&mut world, &[KeyCode::Enter], 1);
                assert_eq!(world.session.menu, Some(Menu::Races));
            }
            assert!(world.session.saves.list().is_empty(), "closing: {closing}");
            assert_eq!(world.session.saves.take_carried(), 50, "passed on once");
            let runs = world.session.saves.past_runs().len();
            assert_eq!(runs, 1 + usize::from(closing), "recorded once");
        }
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// A fresh folder under the system's temp folder for one test.
    fn scratch_dir(name: &str) -> std::path::PathBuf {
        let dir =
            std::env::temp_dir().join(format!("soulink-menu-test-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        dir
    }

    /// A game opened on the saves in `dir`.
    fn opened_at(dir: &std::path::Path, seed: u64) -> World {
        let mut world = opened(seed);
        world.session.saves = Store::at(dir.to_path_buf());
        world.open_front();
        world
    }

    #[test]
    fn a_character_is_let_go_of_when_they_are_no_longer_played() {
        let dir = scratch_dir("let-go");
        let mut world = opened_at(&dir, 8);
        let other = Store::at(dir.clone());
        world.begin(Class::Mage);
        let id = world.session.slot.clone().unwrap();
        assert_eq!(other.hold(&id).unwrap_err(), Held);
        // Left for the menu, and carried on again by the same game.
        world.open_characters();
        assert!(other.hold(&id).is_ok());
        world.resume(&id).unwrap();
        assert_eq!(other.hold(&id).unwrap_err(), Held);
        // Dead for good.
        world.combat.fighter.health = 0.0;
        world.die();
        assert!(other.hold(&id).is_ok());
        // Closed.
        world.begin(Class::Ranger);
        let id = world.session.slot.clone().unwrap();
        assert_eq!(other.hold(&id).unwrap_err(), Held);
        engine::Game::closing(&mut world);
        drop(world);
        assert!(other.hold(&id).is_ok());
        let locks = std::fs::read_dir(&dir)
            .unwrap()
            .filter(|e| e.as_ref().unwrap().path().extension() == Some("lock".as_ref()));
        assert_eq!(locks.count(), 0, "no lock is left behind");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_character_who_died_in_another_copy_since_they_were_listed_is_gone() {
        let dir = scratch_dir("died-elsewhere");
        let mut world = opened_at(&dir, 8);
        world.begin(Class::Mage);
        world.open_characters();
        let mage = only_save(&world);
        let mut other = opened_at(&dir, 9);
        other.resume(&mage.id).unwrap();
        other.combat.fighter.health = 0.0;
        other.die();
        // Still on this copy's list, until they are asked for.
        assert_eq!(world.session.listing.len(), 1);
        ticks(&mut world, &[KeyCode::Enter], 1);
        assert_eq!(world.session.menu, Some(Menu::Characters));
        assert_eq!(
            world.session.characters.message(),
            Some(format!("{} is gone", mage.name).as_str())
        );
        assert!(world.session.listing.is_empty());
        world.save_now();
        assert_eq!(world.session.saves.list(), [], "and is not brought back");
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// Names the folder the other copy of the game is to play in.
    const OTHER_COPY: &str = "SOULINK_TEST_OTHER_COPY";

    /// Not a test of its own: the other copy of the game in
    /// [`a_character_open_in_another_copy_is_refused_until_it_ends`], which
    /// begins a character and plays on until it is killed.
    #[test]
    fn the_other_copy_of_the_game() {
        let Some(dir) = std::env::var_os(OTHER_COPY) else {
            return;
        };
        let mut world = opened_at(dir.as_ref(), 8);
        world.begin(Class::Mage);
        world.character.currency = 70;
        world.save_now();
        println!("\nplaying");
        let _ = std::io::stdin().read_line(&mut String::new());
    }

    #[test]
    fn a_character_open_in_another_copy_is_refused_until_it_ends() {
        use std::{
            io::{BufRead, BufReader},
            process::{Command, Stdio},
        };
        let dir = scratch_dir("other-copy");
        let mut other = Command::new(std::env::current_exe().unwrap())
            .args(["--exact", "--nocapture"])
            .arg("menu::tests::the_other_copy_of_the_game")
            .env(OTHER_COPY, &dir)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();
        let mut said = BufReader::new(other.stdout.take().unwrap()).lines();
        assert!(said.any(|line| line.unwrap() == "playing"));

        let mut world = opened_at(&dir, 8);
        let mage = only_save(&world);
        ticks(&mut world, &[KeyCode::Enter], 1);
        assert_eq!(world.session.menu, Some(Menu::Characters));
        assert_eq!(world.session.slot, None);
        assert_eq!(
            world.session.characters.message(),
            Some(played_elsewhere(&mage.name).as_str())
        );
        // Nor can they be deleted.
        world.session.characters.tell("");
        ticks(&mut world, &[KeyCode::Delete], 1);
        assert_eq!(world.session.characters.confirming(), Some(&mage.id));
        ticks(&mut world, &[KeyCode::Enter], 1);
        assert_eq!(only_save(&world), mage);
        assert_eq!(
            world.session.characters.message(),
            Some(played_elsewhere(&mage.name).as_str())
        );
        // A new one on the same seed is given a save of its own.
        world.begin(Class::Mage);
        assert_ne!(world.session.slot, Some(mage.id.clone()));
        world.open_characters();
        assert_eq!(world.session.listing.len(), 2);

        // Killed, not closed: its lock's file is still there.
        other.kill().unwrap();
        other.wait().unwrap();
        assert!(dir.join(format!("{}.lock", mage.id.0)).is_file());
        world.resume(&mage.id).unwrap();
        assert_eq!(world.character.currency, 70);
        // Let go of, they can be deleted, and leave nothing behind.
        world.open_characters();
        ticks(&mut world, &[KeyCode::Delete], 1);
        ticks(&mut world, &[KeyCode::Enter], 1);
        assert_ne!(only_save(&world).id, mage.id);
        assert_eq!(std::fs::read_dir(&dir).unwrap().count(), 1);
        drop(world);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn after_a_death_both_screens_come_up_as_the_fallen_one_was() {
        use crate::{items::WeaponKind, traits::Trait};
        let mut world = opened(8);
        let pick = Some(Trait::SpellSpecialization);
        let wand = Some(WeaponKind::Wand);
        let class = Class::Apprentice;
        world.begin_as("Grubb Junior", Race::Goblin, class, pick, wand, true);
        ticks(&mut world, &[], 60);
        world.combat.fighter.health = 0.0;
        world.die();
        ticks(&mut world, &[], 70);
        ticks(&mut world, &[KeyCode::Enter], 1);
        assert_eq!(world.session.menu, Some(Menu::Races));
        assert_eq!(world.session.races.name(), "Grubb Junior");
        assert_eq!(world.session.races.selected(), Race::Goblin);
        // Enter twice sets out again as the same, each press one step.
        ticks(&mut world, &[KeyCode::Enter], 5);
        assert_eq!(world.session.menu, Some(Menu::Classes));
        ticks(&mut world, &[KeyCode::Enter], 5);
        assert_eq!(world.session.menu, None);
        let ch = &world.character;
        assert_eq!((ch.name.as_str(), ch.race), ("Grubb Junior", Race::Goblin));
        assert_eq!((ch.class, ch.run_trait, ch.specialty), (class, pick, wand));
        let saved = only_save(&world);
        assert_eq!(
            (saved.name.as_str(), saved.race),
            ("Grubb Junior", Race::Goblin)
        );
        // Whoever comes after someone who still lives has a name to come.
        world.open_characters();
        ticks(&mut world, &[KeyCode::ArrowDown], 1);
        ticks(&mut world, &[KeyCode::Enter], 1);
        assert_eq!(world.session.menu, Some(Menu::Races));
        let names = Race::Goblin.def().names;
        assert!(names.contains(&world.session.races.name()));
    }

    /// Ticks with `text` typed in the first, and the key of its last letter
    /// going down.
    fn type_in(world: &mut World, text: &str, key: KeyCode) {
        let mut input = InputState::default();
        input.key(key, true);
        input.type_text(text);
        for _ in 0..3 {
            world.tick(&input, DT);
            input.end_tick();
        }
    }

    #[test]
    fn a_new_character_is_named_and_given_a_race_and_then_a_class() {
        let mut world = opened(5);
        // A name typed with the letters that are keys to the screens before
        // a run, word of a newer release among them.
        world.session.updates.said = Some(Word::Out("9.8.7".into()));
        ticks(&mut world, &[], 60);
        ticks(&mut world, &[KeyCode::Escape], 1);
        assert!(world.session.card_away.is_some());
        ticks(&mut world, &[KeyCode::Digit6], 1);
        ticks(&mut world, &[KeyCode::Tab], 1);
        for (text, key) in [
            ("U", KeyCode::KeyU),
            ("r", KeyCode::KeyR),
            ("s", KeyCode::KeyS),
            ("w", KeyCode::KeyW),
            ("e", KeyCode::KeyE),
            ("p", KeyCode::KeyP),
            ("1", KeyCode::Digit1),
        ] {
            type_in(&mut world, text, key);
        }
        assert_eq!(world.session.menu, Some(Menu::Races));
        assert_eq!(world.session.races.name(), "Urswep1");
        assert_eq!(world.session.races.selected(), Race::Orc);
        assert_eq!(world.session.updates.presses, 0);
        // Other word would bring its card up; not under the letters.
        world.session.updates.said = Some(longest_word());
        type_in(&mut world, "u", KeyCode::KeyU);
        assert_eq!(world.session.races.name(), "Urswep1u");
        assert_eq!(world.session.updates.presses, 0);
        world.session.updates.said = None;
        // Escape leaves the box, and only then the screen.
        ticks(&mut world, &[KeyCode::Escape], 5);
        assert_eq!(world.session.menu, Some(Menu::Races));
        // On to the classes and back, with all kept.
        ticks(&mut world, &[KeyCode::Enter], 5);
        assert_eq!(world.session.menu, Some(Menu::Classes));
        assert_eq!(world.class_info().race, Race::Orc);
        ticks(&mut world, &[KeyCode::ArrowDown], 1);
        ticks(&mut world, &[KeyCode::Escape], 5);
        assert_eq!(world.session.menu, Some(Menu::Races));
        assert_eq!(world.session.races.name(), "Urswep1u");
        ticks(&mut world, &[KeyCode::Escape], 5);
        assert_eq!(world.session.menu, Some(Menu::Characters));
        ticks(&mut world, &[KeyCode::Enter], 5);
        assert_eq!(world.session.menu, Some(Menu::Races));
        ticks(&mut world, &[KeyCode::Enter], 5);
        assert_eq!(world.session.classes.selected(), Class::Ranger);
        ticks(&mut world, &[KeyCode::Enter], 5);
        assert_eq!(world.session.menu, None);
        let ch = &world.character;
        assert_eq!((ch.name.as_str(), ch.race), ("Urswep1u", Race::Orc));
        assert_eq!(ch.class, Class::Ranger);
        assert_eq!(world.level_label(), "Level 1 Orc Ranger");
        assert_eq!(world.combat.fighter.health, world.combat.fighter.max_health);
    }

    #[test]
    fn one_given_no_name_takes_the_one_suggested() {
        let mut world = opened(5);
        ticks(&mut world, &[KeyCode::Digit3], 1);
        let name = world.session.races.name().to_string();
        assert!(Race::Skeleton.def().names.contains(&name.as_str()));
        ticks(&mut world, &[KeyCode::Enter], 1);
        ticks(&mut world, &[KeyCode::Enter], 1);
        assert_eq!(world.character.name, name);
        assert_eq!(world.character.race, Race::Skeleton);
    }

    #[test]
    fn the_weapon_picked_on_the_class_screen_is_the_one_carried_and_outlives_its_owner() {
        use crate::traits::{self, Trait};
        for pick in [None, Some(Trait::SpellSpecialization)] {
            for &weapon in traits::specialties(Class::Apprentice, pick) {
                let mut world = opened(8);
                world.session.menu = Some(Menu::Classes);
                world.session.classes.select(Class::Apprentice);
                world.session.classes.select_trait(Class::Apprentice, pick);
                let screen = &mut world.session.classes;
                screen.select_specialty(Class::Apprentice, weapon);
                ticks(&mut world, &[KeyCode::Enter], 1);
                for life in 0..2 {
                    assert_eq!(world.session.menu, None, "{weapon:?} life {life}");
                    assert_eq!(world.character.specialty, Some(weapon));
                    assert_eq!(world.character.inventory.held(), Some(weapon));
                    if life == 0 {
                        ticks(&mut world, &[], 60);
                        world.combat.fighter.health = 0.0;
                        world.die();
                        ticks(&mut world, &[], 70);
                        ticks(&mut world, &[KeyCode::Enter], 1);
                        assert_eq!(world.session.menu, Some(Menu::Races));
                        ticks(&mut world, &[KeyCode::Enter], 1);
                        ticks(&mut world, &[KeyCode::Enter], 1);
                    }
                }
            }
        }
    }

    #[test]
    fn the_coin_of_the_dead_waits_for_a_new_character_not_a_saved_one() {
        let mut world = opened(8);
        world.begin(Class::Ranger);
        let ranger = world.session.slot.clone().unwrap();
        world.open_characters();
        world.begin(Class::Mage);
        world.character.currency = 400;
        world.combat.fighter.health = 0.0;
        world.die();
        assert_eq!(world.session.saves.carried(), 20);
        // Carrying the ranger on does not touch it.
        ticks(&mut world, &[], 70);
        ticks(&mut world, &[KeyCode::Enter], 1);
        world.session.menu = Some(Menu::Characters);
        world.resume(&ranger).unwrap();
        assert_eq!(world.character.currency, 0);
        assert_eq!(world.session.saves.carried(), 20);
    }

    #[test]
    fn a_save_that_cannot_be_read_stays_on_the_list_screen() {
        let mut world = opened(8);
        world.begin(Class::Ranger);
        world.open_characters();
        let missing = SaveId("nobody-00000000".to_string());
        assert!(world.resume(&missing).is_err());
        assert_eq!(world.session.menu, Some(Menu::Characters));
        assert_eq!(world.session.slot, None);
        assert!(world.town.is_some());
    }

    /// Ticks as the engine does: the tick, then Discord told.
    fn updates(world: &mut World, keys: &[KeyCode], n: u32) {
        let mut input = InputState::default();
        for &k in keys {
            input.key(k, true);
        }
        for _ in 0..n {
            engine::Game::update(world, &input, DT);
            input.end_tick();
        }
    }

    #[test]
    fn the_link_to_discord_lasts_from_world_to_world() {
        use crate::presence::Link;
        use engine::discord::Presence;
        let mut world = opened(8);
        assert!(!world.discord.is_live(), "a test's world is never live");
        assert_eq!(world.discord.since(), None);
        world.discord = Link::new(Presence::default(), Some(42));
        let details = |world: &World| world.discord.shown().map(|a| a.details.clone());
        let since = |world: &World| world.discord.shown().and_then(|a| a.since);
        updates(&mut world, &[], 1);
        assert_eq!(details(&world).as_deref(), Some("Choosing a class"));
        // A new run.
        world.begin(Class::Ranger);
        updates(&mut world, &[], 1);
        assert_eq!(details(&world).as_deref(), Some("In Town"));
        assert_eq!(world.discord.shown().unwrap().state, "Lv. 1 Human Ranger");
        assert_eq!(since(&world), Some(42));
        // The main menu.
        world.open_characters();
        updates(&mut world, &[], 1);
        assert_eq!(details(&world).as_deref(), Some("Choosing a character"));
        assert_eq!(world.discord.shown().unwrap().state, "");
        assert_eq!(since(&world), Some(42));
        // A death, and the races after it, which Discord hears no more of
        // than of the classes.
        world.begin(Class::Mage);
        world.die();
        updates(&mut world, &[], 70);
        assert_eq!(details(&world).as_deref(), Some("Died in Town"));
        assert_eq!(world.discord.shown().unwrap().state, "Lv. 1 Human Mage");
        updates(&mut world, &[KeyCode::Enter], 1);
        assert_eq!(world.session.menu, Some(Menu::Races));
        assert_eq!(details(&world).as_deref(), Some("Choosing a class"));
        assert_eq!(since(&world), Some(42));
        assert_eq!(world.discord.since(), Some(42));
        // The setting turned off takes the game off the profile; on, back.
        world.prefs.values.discord = false;
        updates(&mut world, &[], 1);
        assert_eq!(world.discord.shown(), None);
        world.prefs.values.discord = true;
        updates(&mut world, &[], 1);
        assert_eq!(details(&world).as_deref(), Some("Choosing a class"));
    }

    #[test]
    fn dealing_in_town_is_kept_by_the_next_save() {
        let mut world = opened(12);
        world.begin(Class::Barbarian);
        let id = world.session.slot.clone().unwrap();
        let stock_before = world.town.as_ref().unwrap().stock.items.len();
        assert!(stock_before > 1);
        // Something is bought: it leaves the stall for the pack.
        let bought = world.town.as_mut().unwrap().stock.items.remove(0);
        world.character.inventory.add(bought.clone()).unwrap();
        world.dealing = Some(Role::Merchant);
        world.open_characters();
        world.resume(&id).unwrap();
        let town = world.town.as_ref().expect("still in town");
        assert_eq!(town.stock.items.len(), stock_before - 1);
        assert!(town.stock.items.iter().all(|item| item.id != bought.id));
        assert!(
            world
                .character
                .inventory
                .items()
                .any(|(_, item)| *item == bought)
        );
        assert_eq!(world.dealing, None, "nobody's screen is up");
    }

    #[test]
    fn an_update_in_place_closes_the_game_whatever_else_is_pressed() {
        for menu in BEFORE_A_RUN {
            let mut world = World::backdrop();
            world.begin(Class::Mage);
            world.open_characters();
            world.session.menu = Some(menu);
            world.session.updates = crate::update::Updater::landed();
            ticks(&mut world, &[KeyCode::Enter], 1);
            assert!(world.pause.quit);
            assert_eq!(world.session.menu, Some(menu), "no run was begun");
        }
    }

    /// The longest word there is of a newer release.
    fn longest_word() -> Word {
        let why = "the game's file could not be replaced";
        Word::Failed("0.10.12".into(), why.into())
    }

    /// Windows with room for the screens, and without.
    const WINDOWS: [(u32, u32); 12] = [
        (1280, 720),
        (1920, 1080),
        (2560, 1440),
        (3840, 2160),
        (1366, 768),
        (1024, 768),
        (800, 600),
        (800, 400),
        (640, 480),
        (640, 320),
        (300, 900),
        (900, 300),
    ];

    /// Every screen before a run.
    const BEFORE_A_RUN: [Menu; 4] = [
        Menu::Characters,
        Menu::Leaderboard,
        Menu::Races,
        Menu::Classes,
    ];

    /// A game on `menu` with one character saved.
    fn opened_on(menu: Menu) -> World {
        let mut world = opened(8);
        world.begin(Class::Mage);
        world.open_characters();
        world.session.menu = Some(menu);
        world
    }

    #[test]
    fn word_of_a_newer_release_is_drawn_on_every_screen_and_only_when_there_is_one() {
        for menu in BEFORE_A_RUN {
            let mut world = opened_on(menu);
            for (w, h) in WINDOWS {
                let quads = |world: &World| {
                    let mut ui = Ui::new(w, h);
                    world.draw_ui(&mut ui);
                    ui.quad_count()
                };
                // The screen by itself, which knows nothing of it, with the
                // version where the line goes.
                let mut alone = Ui::new(w, h);
                let session = &world.session;
                match menu {
                    Menu::Characters => {
                        let screen = &session.characters;
                        screen.draw(&mut alone, &session.listing, save::now());
                    }
                    Menu::Leaderboard => {
                        let screen = &session.leaderboard;
                        screen.draw(&mut alone, &session.past_runs, save::now());
                    }
                    Menu::Races => session.races.draw(&mut alone),
                    Menu::Classes => session.classes.draw(&mut alone, &world.class_info()),
                }
                draw_line(&mut alone, menu, DIM_TEXT, VERSION);
                world.session.updates.said = None;
                assert_eq!(quads(&world), alone.quad_count(), "{menu:?} {w}x{h}");
                world.session.updates.said = Some(longest_word());
                world.session.card_away = None;
                let mut card = Ui::new(w, h);
                world.session.card.draw(&mut card, &longest_word());
                let with = alone.quad_count() + card.quad_count();
                assert_eq!(quads(&world), with, "{menu:?} {w}x{h}: the card");
                world.session.card_away = Some(discriminant(&longest_word()));
                let letters = longest_word().line().chars().filter(|&c| c != ' ').count();
                let with = alone.quad_count() - VERSION.len() + letters;
                assert_eq!(quads(&world), with, "{menu:?} {w}x{h}");
            }
        }
    }

    #[test]
    fn the_version_and_word_of_a_newer_one_are_whole_and_clear_of_every_screen() {
        use crate::saves_ui::SavesLayout;
        for size in WINDOWS {
            for menu in BEFORE_A_RUN {
                let ((w, h), _) = fitted(size, menu.least());
                let (text, r) = update_line(&TownFrame::new(w, h), &longest_word().line());
                assert_eq!(text, longest_word().line(), "{menu:?} {size:?}");
                // The version goes in the middle of the same line.
                let (text, version) = update_line(&TownFrame::new(w, h), VERSION);
                assert_eq!(text, VERSION, "{menu:?} {size:?}");
                assert!(r.encloses(&version), "{menu:?} {size:?}");
                let (panel, k, parts) = match menu {
                    Menu::Characters => {
                        let l = SavesLayout::new(w, h);
                        let f = &l.frame;
                        let hints = f.hints(saves_ui::SAVES_HINTS, saves_ui::SAVES_HINTS_SHORT);
                        let hints = f.hints_rect(hints);
                        let mut parts = vec![l.list.plate, f.status, hints];
                        parts.extend([l.new, l.daily, l.leaderboard, l.settings, l.quit]);
                        (f.panel, f.k(), parts)
                    }
                    Menu::Leaderboard => {
                        let f = TownFrame::new(w, h);
                        (f.panel, f.k(), runs_ui::parts(w, h))
                    }
                    Menu::Races => {
                        let l = ClassLayout::new(w, h);
                        (l.panel, l.k(), crate::race_ui::parts(w, h))
                    }
                    Menu::Classes => {
                        let l = ClassLayout::new(w, h);
                        let mut parts = vec![l.back, l.page, l.permadeath, l.begin];
                        parts.extend(&l.classes);
                        for weapon in [false, true] {
                            parts.push(l.hints_rect(&class_ui::hint_line(weapon, false)));
                        }
                        (l.panel, l.k(), parts)
                    }
                };
                // Inside the iron round the panel, too.
                assert!(panel.inset(5.0 * k).encloses(&r), "{menu:?} {size:?}");
                for part in parts {
                    assert!(!part.overlaps(&r), "{menu:?} {size:?}: {part:?}");
                }
            }
        }
    }

    #[test]
    fn the_card_has_the_keys_until_it_is_put_away_and_u_brings_it_back() {
        for menu in BEFORE_A_RUN {
            let mut world = opened_on(menu);
            world.session.past_runs = save::past_samples();
            ticks(&mut world, &[], 1);
            let screens = |world: &World| {
                let s = &world.session;
                format!(
                    "{:?} {:?} {:?} {:?} {:?}",
                    s.menu, s.characters, s.leaderboard, s.races, s.classes
                )
            };
            let before = screens(&world);
            ticks(&mut world, &[UPDATE_KEY], 5);
            assert_eq!(world.session.updates.presses, 0, "{menu:?}: nothing to get");

            world.session.updates.said = Some(Word::Out("9.8.7".into()));
            ticks(&mut world, &[], 60);
            ticks(&mut world, &[KeyCode::Enter], 5);
            ticks(&mut world, &[KeyCode::ArrowDown], 5);
            assert_eq!(screens(&world), before, "{menu:?}: under the card");
            assert_eq!(world.session.updates.presses, 0, "nor do they get it");
            ticks(&mut world, &[UPDATE_KEY], 5);
            assert_eq!(world.session.updates.presses, 1, "{menu:?}: once a press");

            ticks(&mut world, &[KeyCode::Escape], 5);
            assert!(world.session.card_away.is_some(), "{menu:?}");
            assert_eq!(screens(&world), before, "Escape is the card's alone");
            ticks(&mut world, &[UPDATE_KEY], 5);
            assert_eq!(world.session.card_away, None, "{menu:?}: back up");
            assert_eq!(world.session.updates.presses, 2, "{menu:?}");

            ticks(&mut world, &[KeyCode::Escape], 5);
            ticks(&mut world, &[KeyCode::ArrowDown], 5);
            let moved = screens(&world);
            assert_ne!(moved, before, "{menu:?}: the screen's again");
            world.session.updates.said = Some(longest_word());
            ticks(&mut world, &[KeyCode::ArrowUp], 5);
            assert_eq!(screens(&world), moved, "{menu:?}: other word, card up");
            // Hidden while it is fetched, it stays so as more comes.
            world.session.updates.said = Some(Word::Getting("9.8.7".into(), 1));
            ticks(&mut world, &[], 60);
            ticks(&mut world, &[KeyCode::Escape], 5);
            world.session.updates.said = Some(Word::Getting("9.8.7".into(), 2));
            ticks(&mut world, &[KeyCode::ArrowUp], 5);
            assert_ne!(screens(&world), moved, "{menu:?}: card still away");
            world.begin(Class::Mage);
            ticks(&mut world, &[UPDATE_KEY], 5);
            assert_eq!(world.session.updates.presses, 2, "{menu:?}: in a run");
        }
    }
}
