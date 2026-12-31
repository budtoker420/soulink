//! The card that tells of a newer release (spec 4.11), over whichever
//! screen is up before a run.
//!
//! A board in the middle of the darkened screen: what there is to tell, and
//! the buttons to get the release or put the card away. U and Escape do as
//! the buttons do. Enter does nothing: the card comes up when the network
//! answers, and whoever is pressing Enter just then means to start a run.
//! For the same reason the card takes nothing until it has been up a moment.

use std::{
    cell::Cell,
    mem::{Discriminant, discriminant},
};

use engine::{Color, InputState, KeyCode, MouseButton, Ui, glam::Vec2, ui::fitted};

use crate::{
    hud::{self, Lettering},
    inventory_ui::{
        self as inv, BAD, BONE, BRONZE, BRONZE_DK, DIM_TEXT, GOLD, Rect, SELECT, wrap_text,
    },
    shop_ui::{TownFrame, draw_hover, draw_selection},
    trim,
    update::Word,
};

/// What the player decided on the card.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CardChoice {
    /// Get the release, or try again.
    Install,
    /// Put the card away.
    Later,
}

/// The least the card is laid out at: in a smaller window it is all shrunk
/// to fit.
const LEAST: (u32, u32) = (800, 400);
/// How long the card is up, in seconds, before it takes a key or a click.
const WAIT: f32 = 0.5;

// The card at the design size, from its top-left corner.
const CARD: Vec2 = Vec2::new(720.0, 340.0);
const PAD: f32 = 32.0;
const TITLE_Y: f32 = 30.0;
const VERSION_Y: f32 = 80.0;
const RULE_Y: f32 = 114.0;
/// The lines of text are in the middle of the room between the rule and the
/// buttons, this far apart.
const LINE: f32 = 28.0;
/// How far a release being fetched has come: the bar in the middle of that
/// room, and what it moves the lines over and under it apart.
const BAR: Vec2 = Vec2::new(520.0, 24.0);
const BAR_ROOM: f32 = 44.0;
const BUTTONS_Y: f32 = 258.0;
const BUTTON_H: f32 = 48.0;
const MAIN_W: f32 = 300.0;
const OTHER_W: f32 = 220.0;
const BUTTON_GAP: f32 = 28.0;
/// The box at the start of a button with its key in it: its height, and the
/// air round it and in it.
const KEY_H: f32 = 28.0;
const KEY_PAD: f32 = 10.0;

/// A line of text and where it goes.
pub(crate) struct Line {
    pub rect: Rect,
    lettering: Lettering,
    color: Color,
    pub text: String,
}

impl Line {
    /// `text` with its top at `y`, centred on `cx`.
    pub fn new(lettering: Lettering, cx: f32, y: f32, color: Color, text: String) -> Self {
        let x = (cx - lettering.width(&text) / 2.0).round();
        Self::from_left(lettering, x, y, color, text)
    }

    /// `text` with its top at `y`, beginning at `x`.
    pub fn from_left(lettering: Lettering, x: f32, y: f32, color: Color, text: String) -> Self {
        Self {
            rect: Rect::new(x, y, lettering.width(&text), lettering.height()),
            lettering,
            color,
            text,
        }
    }

    pub fn draw(&self, ui: &mut Ui) {
        let (r, lt) = (self.rect, self.lettering);
        lt.draw(ui, r.x, r.y, self.color, &self.text);
    }
}

/// A button on a card, with its key told in a box at its start. `choice` is
/// what it stands for.
pub(crate) struct Button<C> {
    pub rect: Rect,
    pub choice: C,
    pub key: KeyCode,
    /// The box its key is told in.
    pub key_box: Rect,
    pub key_name: Line,
    pub label: Line,
}

impl<C> Button<C> {
    /// The button filling `rect` on a card laid out on `f`, its `label` in
    /// `color`.
    pub fn new(
        f: &TownFrame,
        rect: Rect,
        choice: C,
        (key, key_name): (KeyCode, &str),
        (color, label): (Color, &str),
    ) -> Self {
        let (k, body) = (f.k(), f.body());
        let key_box = Rect::new(
            rect.x + KEY_PAD * k,
            rect.y + (rect.h - KEY_H * k) / 2.0,
            body.width(key_name) + 2.0 * KEY_PAD * k,
            KEY_H * k,
        );
        let y = rect.y + (rect.h - body.height()) / 2.0;
        let label_x = (key_box.right() + rect.right()) / 2.0;
        Self {
            rect,
            choice,
            key,
            key_box,
            key_name: Line::new(body, key_box.center().x, y, GOLD, key_name.into()),
            label: Line::new(body, label_x, y, color, label.into()),
        }
    }

    /// Draws it with the mouse at `cursor`; the `main` one of a card that has
    /// been up for so many seconds glows and dims, so that the eye finds it.
    pub fn draw(&self, ui: &mut Ui, k: f32, main: Option<f32>, cursor: Option<Vec2>) {
        trim::button(ui, self.rect, k, main.is_some());
        if let Some(up) = main {
            let glow = 0.55 + 0.45 * (up * 4.0).sin();
            trim::rim(ui, self.rect, k, SELECT.with_alpha(glow));
            draw_selection(ui, self.rect, k);
        }
        trim::slot(ui, self.key_box, k, BRONZE_DK);
        self.key_name.draw(ui);
        self.label.draw(ui);
        if cursor.is_some_and(|at| self.rect.contains(at)) {
            draw_hover(ui, self.rect, k);
        }
    }
}

/// Where everything on the card goes, for one screen size and word.
struct CardLayout {
    k: f32,
    panel: Rect,
    rule: Rect,
    lines: Vec<Line>,
    /// The bar, and how full it is from 0 to 1.
    bar: Option<(Rect, f32)>,
    buttons: Vec<Button<CardChoice>>,
}

impl CardLayout {
    fn new(w: u32, h: u32, word: &Word) -> Self {
        use CardChoice::{Install, Later};
        let f = TownFrame::new(w, h);
        let k = f.k();
        let at = ((f.size - CARD) / 2.0).floor();
        let d = |x: f32, y: f32, w: f32, h: f32| f.d(at.x + x, at.y + y, w, h);
        let panel = d(0.0, 0.0, CARD.x, CARD.y);
        let (cx, room) = (panel.center().x, (CARD.x - 2.0 * PAD) * k);
        let body = f.body();

        let (title, version, says, buttons) = match word {
            Word::Out(version) => (
                "Update available",
                version,
                vec![
                    (BONE, "The game closes and the new one starts.".to_string()),
                    (DIM_TEXT, "Your saves and settings are left alone.".into()),
                ],
                vec![(Install, "Install"), (Later, "Later")],
            ),
            Word::Getting(version, come) => (
                "Getting the update",
                version,
                vec![
                    (inv::SHEEN, format!("{come}%")),
                    (BONE, "The game restarts by itself when done.".into()),
                ],
                vec![(Later, "Hide")],
            ),
            Word::Failed(version, why) => (
                "The update did not work",
                version,
                vec![
                    (BAD, format!("{why}.")),
                    (DIM_TEXT, "The game is as it was.".into()),
                ],
                vec![(Install, "Try again"), (Later, "Later")],
            ),
        };

        let bar = match word {
            Word::Getting(_, come) => {
                let at = (Vec2::new(CARD.x, RULE_Y + BUTTONS_Y) - BAR) / 2.0;
                Some((d(at.x, at.y, BAR.x, BAR.y), f32::from(*come) / 100.0))
            }
            _ => None,
        };
        let apart = if bar.is_some() { BAR_ROOM } else { 0.0 };

        let version = format!(
            "Soulink {version} is out. You have {}.",
            env!("CARGO_PKG_VERSION")
        );
        let y = |y: f32| panel.y + y * k;
        let mut lines = vec![
            Line::new(
                Lettering::plain(4 * f.scale),
                cx,
                y(TITLE_Y),
                GOLD,
                title.into(),
            ),
            Line::new(body, cx, y(VERSION_Y), BONE, body.fit(&version, room)),
        ];
        let said: Vec<_> = says
            .iter()
            .flat_map(|(color, text)| {
                let wrapped = wrap_text(body, text, room, 3);
                wrapped.into_iter().map(|line| (*color, line))
            })
            .collect();
        let top = (RULE_Y + BUTTONS_Y - said.len() as f32 * LINE - apart) / 2.0;
        let top = y(top) + (LINE * k - body.height()) / 2.0;
        for (i, (color, text)) in said.into_iter().enumerate() {
            let down = i as f32 * LINE + i.min(1) as f32 * apart;
            let y = (top + down * k).round();
            lines.push(Line::new(body, cx, y, color, text));
        }

        let width = |choice| match choice {
            Install => MAIN_W,
            Later => OTHER_W,
        };
        let gaps = (buttons.len() - 1) as f32 * BUTTON_GAP;
        let all: f32 = buttons.iter().map(|&(c, _)| width(c)).sum::<f32>() + gaps;
        let mut x = (CARD.x - all) / 2.0;
        let buttons = buttons
            .into_iter()
            .map(|(choice, label)| {
                let rect = d(x, BUTTONS_Y, width(choice), BUTTON_H);
                x += width(choice) + BUTTON_GAP;
                let (key, key_name, color) = match choice {
                    Install => (KeyCode::KeyU, "U", inv::SHEEN),
                    Later => (KeyCode::Escape, "Esc", BONE),
                };
                Button::new(&f, rect, choice, (key, key_name), (color, label))
            })
            .collect();

        Self {
            k,
            panel,
            rule: d(PAD, RULE_Y, CARD.x - 2.0 * PAD, 1.0),
            lines,
            bar,
            buttons,
        }
    }
}

/// The card's state between ticks.
#[derive(Debug, Clone)]
pub struct UpdateCard {
    /// Which kind of word it told at the last tick, and for how long it has.
    tells: Option<Discriminant<Word>>,
    up: f32,
    /// The mouse, as the card is laid out.
    cursor: Option<Vec2>,
    /// The screen size at the last draw, for the mouse in `update`.
    screen_size: Cell<(u32, u32)>,
}

impl Default for UpdateCard {
    fn default() -> Self {
        Self {
            tells: None,
            up: 0.0,
            cursor: None,
            screen_size: Cell::new((inv::DESIGN_W, inv::DESIGN_H)),
        }
    }
}

impl UpdateCard {
    /// One tick with the card up, telling `word`. `Some` when the player
    /// has decided something.
    pub fn update(&mut self, word: &Word, input: &InputState, dt: f32) -> Option<CardChoice> {
        let ((w, h), shrunk) = fitted(self.screen_size.get(), LEAST);
        self.cursor = input.cursor_pos().map(|at| at / shrunk);
        // What was meant for the screen under it, or for the last word, is
        // not an answer to this one.
        if self.tells != Some(discriminant(word)) {
            self.tells = Some(discriminant(word));
            self.up = 0.0;
        }
        let early = self.up < WAIT;
        self.up += dt;
        if early {
            return None;
        }
        let click = self
            .cursor
            .filter(|_| input.mouse_pressed(MouseButton::Left));
        CardLayout::new(w, h, word)
            .buttons
            .iter()
            .find(|b| input.was_pressed(b.key) || click.is_some_and(|at| b.rect.contains(at)))
            .map(|b| b.choice)
    }

    /// Draws the card over what is on `ui`.
    pub fn draw(&self, ui: &mut Ui, word: &Word) {
        self.screen_size.set(ui.size());
        ui.fade_to_black(inv::DIM);
        ui.at_least(LEAST, |ui| {
            let l = CardLayout::new(ui.width(), ui.height(), word);
            let k = l.k;
            inv::board_panel(ui, l.panel, k);
            ui.rect(l.rule.x, l.rule.y, l.rule.w, l.rule.h, BRONZE_DK);
            for line in &l.lines {
                line.draw(ui);
            }
            if let Some((r, fill)) = l.bar {
                trim::slot(ui, r, k, BRONZE);
                hud::bar_fill(ui, r.inset(3.0 * k), fill, hud::STAMINA, k);
            }
            for b in &l.buttons {
                let main = (b.choice == CardChoice::Install).then_some(self.up);
                b.draw(ui, k, main, self.cursor);
            }
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use CardChoice::{Install, Later};

    const DT: f32 = 1.0 / 60.0;

    const WINDOWS: [(u32, u32); 10] = [
        (1280, 720),
        (1920, 1080),
        (2560, 1440),
        (3840, 2160),
        (1024, 768),
        (800, 600),
        (800, 400),
        (640, 320),
        (300, 900),
        (900, 300),
    ];

    fn words() -> [Word; 5] {
        let version = || "0.10.12".to_string();
        [
            Word::Out(version()),
            Word::Getting(version(), 42),
            Word::Failed(version(), "the game's file could not be replaced".into()),
            Word::Getting(version(), 0),
            Word::Getting(version(), 100),
        ]
    }

    /// A card on a window of `size` that has told `word` long enough.
    fn card(size: (u32, u32), word: &Word) -> UpdateCard {
        let mut card = UpdateCard::default();
        card.draw(&mut Ui::new(size.0, size.1), word);
        for _ in 0..40 {
            assert_eq!(card.update(word, &InputState::default(), DT), None);
        }
        card
    }

    fn press(key: KeyCode) -> InputState {
        let mut input = InputState::default();
        input.key(key, true);
        input
    }

    fn click(at: Vec2) -> InputState {
        let mut input = InputState::default();
        input.set_cursor_pos(Some(at));
        input.mouse_button(MouseButton::Left, true);
        input
    }

    #[test]
    fn everything_fits_on_the_card_at_any_window() {
        for size in WINDOWS {
            for word in words() {
                let ((w, h), _) = fitted(size, LEAST);
                let l = CardLayout::new(w, h, &word);
                let what = format!("{size:?} {word:?}");
                let screen = Rect::new(0.0, 0.0, w as f32, h as f32);
                assert!(screen.encloses(&l.panel), "{what}");

                let mut parts = vec![l.rule];
                parts.extend(l.bar.map(|(r, _)| r));
                parts.extend(l.lines.iter().map(|line| line.rect));
                parts.extend(l.buttons.iter().map(|b| b.rect));
                for (i, a) in parts.iter().enumerate() {
                    assert!(l.panel.inset(16.0 * l.k).encloses(a), "{what}: {a:?}");
                    for b in &parts[..i] {
                        assert!(!a.overlaps(b), "{what}: {a:?} on {b:?}");
                    }
                }
                for b in &l.buttons {
                    let label = b.label.rect;
                    assert!(b.rect.encloses(&b.key_box), "{what}");
                    assert!(b.key_box.encloses(&b.key_name.rect), "{what}");
                    assert!(b.rect.encloses(&label), "{what}");
                    assert!(!label.overlaps(&b.key_box), "{what}");
                }
                for line in &l.lines {
                    assert!(!line.text.contains(".."), "{what}: {}", line.text);
                }
                let text: Vec<_> = l.lines.iter().map(|line| line.text.as_str()).collect();
                let text = text.join(" ");
                assert!(text.contains("Soulink 0.10.12 is out"), "{what}: {text}");
                if let Word::Failed(_, why) = &word {
                    assert!(text.contains(why.as_str()), "{what}: {text}");
                }
                let fill = l.bar.map(|(_, fill)| fill);
                if let Word::Getting(_, come) = &word {
                    assert!(text.contains(&format!(" {come}% ")), "{what}: {text}");
                    assert_eq!(fill, Some(f32::from(*come) / 100.0), "{what}");
                } else {
                    assert_eq!(fill, None, "{what}");
                }
            }
        }
    }

    #[test]
    fn the_keys_answer_and_enter_does_not() {
        for word in words() {
            let main = (!matches!(word, Word::Getting(..))).then_some(Install);
            for (key, want) in [
                (KeyCode::KeyU, main),
                (KeyCode::Escape, Some(Later)),
                (KeyCode::Enter, None),
                (KeyCode::NumpadEnter, None),
                (KeyCode::Space, None),
            ] {
                let got = card((1280, 720), &word).update(&word, &press(key), DT);
                assert_eq!(got, want, "{word:?} {key:?}");
            }
        }
    }

    #[test]
    fn a_click_takes_the_button_under_it_at_any_window() {
        for size in WINDOWS {
            for word in words() {
                let ((w, h), k) = fitted(size, LEAST);
                let l = CardLayout::new(w, h, &word);
                let choices: Vec<_> = l.buttons.iter().map(|b| b.choice).collect();
                match word {
                    Word::Getting(..) => assert_eq!(choices, [Later]),
                    _ => assert_eq!(choices, [Install, Later]),
                }
                for b in &l.buttons {
                    let input = click(b.rect.center() * k);
                    let got = card(size, &word).update(&word, &input, DT);
                    assert_eq!(got, Some(b.choice), "{size:?} {word:?}");
                }
                let input = click(l.lines[0].rect.center() * k);
                assert_eq!(card(size, &word).update(&word, &input, DT), None);
            }
        }
    }

    #[test]
    fn nothing_is_taken_until_a_word_has_been_up_a_moment() {
        let [out, getting, failed, ..] = words();
        let mut card = UpdateCard::default();
        for word in [&out, &getting, &failed, &out] {
            let button = CardLayout::new(1280, 720, word).buttons.pop().unwrap();
            for i in 0..29 {
                for input in [
                    press(KeyCode::KeyU),
                    press(KeyCode::Escape),
                    click(button.rect.center()),
                ] {
                    let got = card.update(word, &input, DT / 3.0);
                    assert_eq!(got, None, "{word:?} {i}");
                }
            }
            card.update(word, &InputState::default(), 0.1);
            let got = card.update(word, &press(KeyCode::Escape), DT);
            assert_eq!(got, Some(Later), "{word:?}");
        }
    }
}
