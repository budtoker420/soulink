//! What the hands do on the screens, heard: one screen giving way to
//! another, the choice moving, something chosen. It is told in one place for
//! all of them, by comparing where the screens stood before a tick with
//! where they stand after it ([`World::touch_cue`]). What a screen alone
//! can know (a thing put on, a refusal) it hands back in its outcome as a
//! cue, and that is heard instead ([`World::touched`]).

use engine::{InputState, MouseButton};

use crate::{
    altar_ui, character_ui, inventory_ui,
    items::{Class, WeaponKind},
    map_ui::MapUp,
    menu::Menu,
    races::Race,
    saves_ui, settings_ui, shop_ui,
    sound::{Cue, SoundId},
    tabs::Tab,
    town::Role,
    traits::Trait,
    world::World,
};

/// Least seconds between two ticks of the choice moving: a mouse swept over
/// the pack is a few ticks and not a rattle.
const MOVE_EVERY: f32 = 0.045;

/// Which screen is up.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Screen {
    Pack,
    Sheet(Tab),
    Map,
    /// Across the counter from whoever sells.
    Counter,
    Trainer,
    Altar,
    Pause,
    Characters,
    Leaderboard,
    Races,
    Classes,
}

impl Screen {
    /// Whether it is something of the player's own that is opened and shut:
    /// the pack, or what is kept in it.
    fn is_opened(self) -> bool {
        matches!(
            self,
            Self::Pack | Self::Sheet(_) | Self::Map | Self::Counter
        )
    }
}

/// What the choice or the mouse can be on, on any screen.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum On {
    Cell(inventory_ui::Focus),
    Kit(usize),
    Goods(shop_ui::ShopFocus),
    Lesson(usize),
    Line(character_ui::Pick),
    Save(saves_ui::Pick),
    /// A past run, by its place on the leaderboard.
    PastRun(usize),
    /// A race, and which of its names is suggested or drawn.
    Race(Race, usize),
    Class(Class, Option<Trait>, Option<WeaponKind>),
    Row(settings_ui::Row),
    Plate(altar_ui::Answer),
}

/// Where the screens stand at one moment.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) struct Touch {
    screen: Option<Screen>,
    /// What is chosen on it, and what the mouse is on, if it is on anything
    /// and is not itself the choice.
    chosen: Option<On>,
    pointed: Option<On>,
    /// Its switch, if it has one: death for good, a deletion asked about, the
    /// daily runs on show, or the keys going to a name;
    /// with no screen up, the side map.
    switch: bool,
}

/// What a tick that took the screens from `before` to `after` sounds like,
/// with or without a mouse button pressed in it.
fn cue(before: &Touch, after: &Touch, clicked: bool) -> Option<Cue> {
    let press = Some(Cue::new(SoundId::UiPress));
    if before.screen != after.screen {
        // The map is parchment: lighter and quicker than the pack's flap.
        let own = |id, screen| {
            let cue = Cue::new(id);
            Some(match screen {
                Screen::Map => cue.rate(1.15).gain(0.7),
                _ => cue,
            })
        };
        return match (before.screen, after.screen) {
            // The altar has spoken for itself (see [`crate::sound::use_cue`]).
            (None, Some(Screen::Altar)) => None,
            (None, Some(s)) if s.is_opened() => own(SoundId::PackOpen, s),
            (Some(s), None) if s.is_opened() => own(SoundId::PackClose, s),
            _ => press,
        };
    }
    if after.screen.is_none() {
        return press.filter(|_| after.switch != before.switch);
    }
    // A screen that has only now settled on a first choice was not touched.
    let chose = before.chosen.is_some() && after.chosen != before.chosen;
    if after.switch != before.switch || (clicked && chose) {
        return press;
    }
    let onto = after.pointed.is_some() && after.pointed != before.pointed;
    (chose || onto).then(|| Cue::new(SoundId::UiMove))
}

impl World {
    /// Where the screens stand now.
    pub(crate) fn touch(&self) -> Touch {
        let on = |screen, chosen, pointed| Touch {
            screen: Some(screen),
            chosen,
            pointed,
            switch: false,
        };
        // Over a run, or over the characters screen.
        if self.pause.open {
            let row = On::Row(self.pause.selected());
            return on(Screen::Pause, Some(row), None);
        }
        match self.session.menu {
            Some(Menu::Characters) => {
                let s = &self.session.characters;
                return Touch {
                    switch: s.confirming().is_some(),
                    ..on(
                        Screen::Characters,
                        Some(On::Save(s.selected())),
                        s.hovered().map(On::Save),
                    )
                };
            }
            Some(Menu::Leaderboard) => {
                let s = &self.session.leaderboard;
                return Touch {
                    switch: s.daily(),
                    ..on(
                        Screen::Leaderboard,
                        Some(On::PastRun(s.selected())),
                        s.hovered().map(On::PastRun),
                    )
                };
            }
            Some(Menu::Races) => {
                let s = &self.session.races;
                let picked = On::Race(s.selected(), s.suggested());
                return Touch {
                    switch: s.typing(),
                    ..on(Screen::Races, Some(picked), None)
                };
            }
            Some(Menu::Classes) => {
                let s = &self.session.classes;
                let class = s.selected();
                let picked = On::Class(class, s.run_trait(class), s.specialty(class));
                return Touch {
                    switch: s.permadeath(),
                    ..on(Screen::Classes, Some(picked), None)
                };
            }
            None => {}
        }
        let counter = |s: &shop_ui::ShopScreen| {
            on(
                Screen::Counter,
                Some(On::Goods(s.focus())),
                s.card_focus().map(On::Goods),
            )
        };
        match self.dealing {
            Some(Role::Merchant) => return counter(&self.shop),
            Some(Role::Jeweller) => return counter(&self.jeweller),
            Some(Role::Smuggler) => return counter(&self.smuggler),
            Some(Role::Trainer) => {
                return on(
                    Screen::Trainer,
                    Some(On::Lesson(self.trainer.selected())),
                    self.trainer.hovered().map(On::Lesson),
                );
            }
            None => {}
        }
        if self.bargain.is_some() {
            return on(
                Screen::Altar,
                None,
                self.altar_card.hovered().map(On::Plate),
            );
        }
        if self.inventory_open {
            let s = &self.screen;
            let pointed = s.hovered().map(On::Cell);
            return on(
                Screen::Pack,
                Some(On::Cell(s.focus())),
                pointed.or(s.hovered_kit().map(On::Kit)),
            );
        }
        if self.character_open {
            let s = &self.character_screen;
            let pointed = s.hovered().map(On::Line);
            return on(Screen::Sheet(s.page()), s.chosen().map(On::Line), pointed);
        }
        match self.map_up {
            MapUp::Full => on(Screen::Map, None, None),
            // No screen, as the hands have none of it: a switch.
            up => Touch {
                switch: up == MapUp::Side,
                ..Touch::default()
            },
        }
    }

    /// The sound of what the hands did in the tick that began with the
    /// screens at `before`: what the screen itself said of it, or else what
    /// can be seen to have changed.
    pub(crate) fn touch_cue(&mut self, before: &Touch, input: &InputState, dt: f32) -> Option<Cue> {
        self.move_wait = (self.move_wait - dt).max(0.0);
        let clicked = [MouseButton::Left, MouseButton::Right]
            .into_iter()
            .any(|b| input.mouse_pressed(b));
        let said = self.touched.take();
        let cue = said.or_else(|| cue(before, &self.touch(), clicked))?;
        if cue.id == SoundId::UiMove {
            if self.move_wait > 0.0 {
                return None;
            }
            self.move_wait = MOVE_EVERY;
        }
        Some(cue)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        items::{Place, Slot},
        run::Run,
    };
    use engine::{KeyCode, glam::Vec2};

    const DT: f32 = 1.0 / 60.0;

    /// What is heard of the hands over a tick of `world` with `input`.
    fn heard(world: &mut World, input: &InputState) -> Option<SoundId> {
        let before = world.touch();
        world.tick_all(input, DT);
        world.touch_cue(&before, input, DT).map(|c| c.id)
    }

    /// The same with `key` pressed, a moment after whatever was last done.
    fn press(world: &mut World, key: KeyCode) -> Option<SoundId> {
        world.move_wait = 0.0;
        let mut input = InputState::default();
        input.key(key, true);
        heard(world, &input)
    }

    #[test]
    fn an_altars_card_adds_nothing_to_the_toll_it_comes_up_with() {
        let mut world = World::new(Run::new(2));
        world.combat.enemies.clear();
        world.ground.clear();
        world.combat.altars.clear();
        assert!(world.stand_altar());
        assert_eq!(press(&mut world, crate::world::USE_KEY), None);
        assert_eq!(world.bargain, Some(0));
        assert_eq!(press(&mut world, KeyCode::Escape), Some(SoundId::UiPress));
    }

    #[test]
    fn the_pack_is_heard_opening_moving_wearing_and_shutting() {
        use SoundId::*;
        let mut world = World::new(Run::new(2));
        let still = InputState::default();
        assert_eq!(heard(&mut world, &still), None);
        assert_eq!(press(&mut world, inventory_ui::TOGGLE_KEY), Some(PackOpen));
        assert_eq!(heard(&mut world, &still), None, "at rest");
        assert_eq!(press(&mut world, KeyCode::ArrowRight), Some(UiMove));
        assert_eq!(press(&mut world, KeyCode::ArrowLeft), Some(UiMove));
        // The weapon taken off, by its own sound, and put on again.
        let weapon = Place::Equipped(Slot::MainHand);
        let made = |world: &World, at| {
            let item = world.character.inventory.get(at).expect("a weapon");
            crate::sound::handle_cue(item, crate::sound::Handling::PutOn).id
        };
        let id = made(&world, weapon);
        let at = world.character.inventory.unequip(Slot::MainHand).unwrap();
        while world.screen.selected() != at {
            assert_eq!(press(&mut world, KeyCode::ArrowRight), Some(UiMove));
        }
        assert_eq!(press(&mut world, KeyCode::Enter), Some(id));
        assert_eq!(made(&world, weapon), id);
        // Its cell is empty now, and there is nothing to put on.
        assert_eq!(press(&mut world, KeyCode::Enter), Some(Deny));
        assert_eq!(press(&mut world, character_ui::TOGGLE_KEY), Some(UiPress));
        assert_eq!(press(&mut world, KeyCode::Escape), Some(PackClose));
        assert_eq!(press(&mut world, crate::map_ui::MAP_KEY), Some(UiPress));
        assert_eq!(press(&mut world, inventory_ui::TOGGLE_KEY), Some(PackOpen));
        assert_eq!(press(&mut world, KeyCode::Escape), Some(PackClose));
        assert_eq!(press(&mut world, crate::map_ui::MAP_KEY), Some(PackOpen));
        assert_eq!(press(&mut world, crate::map_ui::MAP_KEY), Some(PackClose));
    }

    #[test]
    fn the_mouse_ticks_onto_cells_and_never_rattles() {
        let mut world = World::new(Run::new(2));
        press(&mut world, inventory_ui::TOGGLE_KEY);
        let (w, h) = (inventory_ui::DESIGN_W, inventory_ui::DESIGN_H);
        let l = inventory_ui::Layout::new(w, h);
        let mut on = |at: Option<Vec2>| {
            let mut input = InputState::default();
            input.set_cursor_pos(at);
            heard(&mut world, &input)
        };
        let cell = |i| Some(l.cell(Place::Backpack(i)).unwrap().center());
        for _ in 0..5 {
            on(None);
        }
        assert_eq!(on(cell(1)), Some(SoundId::UiMove));
        assert_eq!(on(cell(1)), None, "at rest");
        // Swept over cell after cell, a tick each: heard now and then.
        let ticks = (0..18).filter(|&i| on(cell(i)).is_some()).count();
        assert!((4..=8).contains(&ticks), "{ticks}");
        // Off everything makes no sound.
        for _ in 0..5 {
            on(cell(3));
        }
        assert_eq!(on(Some(Vec2::ONE)), None);
    }

    #[test]
    fn the_other_screens_answer_the_hands_too() {
        use SoundId::*;
        let mut world = World::new(Run::new(2));
        assert_eq!(press(&mut world, KeyCode::Escape), Some(UiPress));
        assert_eq!(press(&mut world, KeyCode::ArrowDown), Some(UiMove));
        while !matches!(world.pause.selected(), settings_ui::Row::Fullscreen) {
            press(&mut world, KeyCode::ArrowDown);
        }
        assert_eq!(press(&mut world, KeyCode::Enter), Some(UiPress));
        assert_eq!(press(&mut world, KeyCode::Escape), Some(UiPress));

        // The characters screen's plates, the leaderboard, and back.
        world.session.menu = Some(Menu::Characters);
        assert_eq!(press(&mut world, KeyCode::ArrowDown), Some(UiMove));
        assert_eq!(press(&mut world, KeyCode::ArrowDown), Some(UiMove));
        assert_eq!(press(&mut world, KeyCode::Enter), Some(UiPress));
        assert_eq!(world.session.menu, Some(Menu::Leaderboard));
        assert_eq!(press(&mut world, KeyCode::ArrowRight), Some(UiPress));
        let before = world.touch();
        world.session.menu = Some(Menu::Characters);
        let back = cue(&before, &world.touch(), false);
        assert_eq!(back.unwrap().id, UiPress);

        // The race screen: a race, a name drawn, the box begun and left, and
        // on.
        world.session.menu = Some(Menu::Races);
        assert_eq!(press(&mut world, KeyCode::ArrowDown), Some(UiMove));
        assert_eq!(press(&mut world, KeyCode::KeyR), Some(UiMove));
        assert_eq!(press(&mut world, KeyCode::Tab), Some(UiPress));
        assert_eq!(press(&mut world, KeyCode::KeyR), None, "a letter");
        assert_eq!(press(&mut world, KeyCode::Escape), Some(UiPress));
        assert_eq!(press(&mut world, KeyCode::Enter), Some(UiPress));
        assert_eq!(world.session.menu, Some(Menu::Classes));

        // The class screen: a card, death for good or not, and beginning.
        assert_eq!(press(&mut world, KeyCode::ArrowRight), Some(UiMove));
        assert_eq!(press(&mut world, KeyCode::Enter), Some(UiPress));
        assert!(world.session.menu.is_none());

        // The merchant: the counter opened, a thing sold, one not there.
        world.dealing = Some(Role::Merchant);
        world.town.as_mut().expect("in town").stock.items.clear();
        world.shop.opened();
        let (from, to) = (Touch::default(), world.touch());
        assert_eq!(cue(&from, &to, false).unwrap().id, PackOpen);
        assert_eq!(press(&mut world, KeyCode::Enter), Some(Deny));
        assert_eq!(press(&mut world, KeyCode::Escape), Some(PackClose));
    }
}
