//! The card an altar offers its bargain on (spec 4.1f): what is given, what
//! is asked for it and how long both last, and two plates, to strike it or to
//! walk away. The dungeon stands still while it is up ([`World::bargain`]).
//!
//! E, Enter or a click strikes it, but not until the card has been up a
//! moment: a second press of the key that opened it is no answer to it.
//! Escape or a click walks away, at any time.
//!
//! [`World::bargain`]: crate::world::World::bargain

use std::cell::Cell;

use engine::{Color, InputState, KeyCode, MouseButton, Ui, glam::Vec2, ui::fitted};

use crate::{
    altars::Terms,
    etching::{self, Mark},
    hud::Lettering,
    inventory_ui::{
        self as inv, BAD, BONE, BRONZE_DK, DIM_TEXT, GOLD, GOOD, Rect, SHEEN, wrap_text,
    },
    pixel_art::Style,
    shop_ui::TownFrame,
    sigils::Sigil,
    update_ui::{Button, Line},
    world::USE_KEY,
};

/// What the player decided on the card.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Answer {
    Strike,
    WalkAway,
}

/// The least the card is laid out at: in a smaller window it is all shrunk
/// to fit.
const LEAST: (u32, u32) = (800, 480);
/// How long the card is up, in seconds, before it can be struck.
const WAIT: f32 = 0.3;
/// Keys that strike it, besides the one its plate names.
const ENTER: [KeyCode; 2] = [KeyCode::Enter, KeyCode::NumpadEnter];

// The card at the design size, from its top-left corner. It is as high as
// what it has to tell.
const CARD_W: f32 = 720.0;
const PAD: f32 = 32.0;
const SEAL: f32 = 60.0;
const TITLE_Y: f32 = 32.0;
const OFFERS_Y: f32 = 72.0;
const RULE_Y: f32 = 108.0;
/// Where the rows begin and what is said in them does, how far apart its
/// lines are, and the air between two rows.
const ROWS_Y: f32 = 126.0;
const SAID_X: f32 = 150.0;
const LINE: f32 = 26.0;
const ROW_GAP: f32 = 10.0;
/// Air between the rows and the plates, and under those.
const PLATES_GAP: f32 = 18.0;
const FOOT: f32 = 32.0;
const PLATE: Vec2 = Vec2::new(300.0, 48.0);
const PLATE_GAP: f32 = 28.0;
/// The most lines any one row takes.
const MOST: usize = 4;

/// Where everything on the card goes, for one screen size and bargain.
struct CardLayout {
    k: f32,
    panel: Rect,
    seal: Rect,
    rule: Rect,
    lines: Vec<Line>,
    plates: [Button<Answer>; 2],
}

impl CardLayout {
    fn new(w: u32, h: u32, terms: &Terms) -> Self {
        let f = TownFrame::new(w, h);
        let (k, body) = (f.k(), f.body());
        let def = terms.bargain.def();
        let mut rows = vec![
            ("Gift", GOOD, BONE, terms.gift.as_str()),
            ("Price", BAD, BONE, terms.price.as_str()),
            ("Lasts", DIM_TEXT, DIM_TEXT, def.lasts.told()),
        ];
        if let Some(why) = &terms.refused {
            rows.push(("Not now", BAD, BAD, why.as_str()));
        }
        let room = (CARD_W - PAD - SAID_X) * k;
        // Each line, and how far down the rows it is.
        let (mut said, mut down) = (Vec::new(), 0.0);
        for (label, label_color, color, text) in rows {
            said.push((PAD, down, label_color, label.to_string()));
            for line in wrap_text(body, text, room, MOST) {
                said.push((SAID_X, down, color, line));
                down += LINE;
            }
            down += ROW_GAP;
        }
        let plates_y = ROWS_Y + down - ROW_GAP + PLATES_GAP;
        let card = Vec2::new(CARD_W, plates_y + PLATE.y + FOOT);
        let at = ((f.size - card) / 2.0).floor();
        let d = |x: f32, y: f32, w: f32, h: f32| f.d(at.x + x, at.y + y, w, h);

        let line = |x: f32, y: f32, lettering: Lettering, color: Color, text: String| {
            let top = f.p(at.x + x, at.y + y);
            Line::from_left(lettering, top.x, top.y, color, text)
        };
        let title_x = PAD + SEAL + 18.0;
        let mut lines = vec![
            line(
                title_x,
                TITLE_Y,
                Lettering::plain(4 * f.scale),
                GOLD,
                def.name.into(),
            ),
            line(title_x, OFFERS_Y, body, DIM_TEXT, "The altar offers".into()),
        ];
        lines.extend(
            said.into_iter()
                .map(|(x, down, color, text)| line(x, ROWS_Y + down, body, color, text)),
        );

        let x = (CARD_W - 2.0 * PLATE.x - PLATE_GAP) / 2.0;
        let plate = |x: f32| d(x, plates_y, PLATE.x, PLATE.y);
        let strikes = if terms.refused.is_none() {
            SHEEN
        } else {
            DIM_TEXT
        };
        Self {
            k,
            panel: d(0.0, 0.0, card.x, card.y),
            seal: d(PAD, 32.0, SEAL, SEAL),
            rule: d(PAD, RULE_Y, CARD_W - 2.0 * PAD, 1.0),
            lines,
            plates: [
                Button::new(
                    &f,
                    plate(x),
                    Answer::Strike,
                    (USE_KEY, "E"),
                    (strikes, "Strike it"),
                ),
                Button::new(
                    &f,
                    plate(x + PLATE.x + PLATE_GAP),
                    Answer::WalkAway,
                    (KeyCode::Escape, "Esc"),
                    (BONE, "Walk away"),
                ),
            ],
        }
    }

    /// The plate under `at`, if one is.
    fn on(&self, at: Option<Vec2>) -> Option<Answer> {
        let at = at?;
        let plate = self.plates.iter().find(|p| p.rect.contains(at))?;
        Some(plate.choice)
    }
}

/// The card's state between ticks.
#[derive(Debug, Clone)]
pub struct AltarCard {
    /// Seconds it has been up.
    up: f32,
    /// The mouse, as the card is laid out, and the plate it is on.
    cursor: Option<Vec2>,
    hovered: Option<Answer>,
    /// The screen size at the last draw, for the mouse in `update`.
    screen_size: Cell<(u32, u32)>,
}

impl Default for AltarCard {
    fn default() -> Self {
        Self {
            up: 0.0,
            cursor: None,
            hovered: None,
            screen_size: Cell::new((inv::DESIGN_W, inv::DESIGN_H)),
        }
    }
}

impl AltarCard {
    /// It has just been put up.
    pub fn opened(&mut self) {
        (self.up, self.cursor, self.hovered) = (0.0, None, None);
    }

    /// The plate the mouse is on.
    pub fn hovered(&self) -> Option<Answer> {
        self.hovered
    }

    /// One tick with the card up, telling `terms`. `Some` when the player
    /// has decided, whether or not they can pay.
    pub fn update(&mut self, terms: &Terms, input: &InputState, dt: f32) -> Option<Answer> {
        let ((w, h), shrunk) = fitted(self.screen_size.get(), LEAST);
        let l = CardLayout::new(w, h, terms);
        self.cursor = input.cursor_pos().map(|at| at / shrunk);
        self.hovered = l.on(self.cursor);
        let early = self.up < WAIT;
        self.up += dt;
        let clicked = self
            .hovered
            .filter(|_| input.mouse_pressed(MouseButton::Left));
        let keyed = l.plates.iter().find(|p| input.was_pressed(p.key));
        let entered = ENTER.iter().any(|&key| input.was_pressed(key));
        clicked
            .or(keyed.map(|p| p.choice))
            .or(entered.then_some(Answer::Strike))
            .filter(|&answer| !early || answer == Answer::WalkAway)
    }

    /// Draws the card over what is on `ui`.
    pub fn draw(&self, ui: &mut Ui, terms: &Terms) {
        self.screen_size.set(ui.size());
        ui.fade_to_black(inv::DIM);
        ui.at_least(LEAST, |ui| {
            let l = CardLayout::new(ui.width(), ui.height(), terms);
            let k = l.k;
            inv::board_panel(ui, l.panel, k);
            inv::portrait(ui, l.seal, k, |ui| {
                let r = l.seal.inset(6.0 * k);
                let mark = Mark::Sigil(Sigil::Bargain);
                etching::draw(ui, mark, r.x, r.y, r.w, Color::WHITE, Style::Full);
            });
            ui.rect(l.rule.x, l.rule.y, l.rule.w, l.rule.h, BRONZE_DK);
            for line in &l.lines {
                line.draw(ui);
            }
            for plate in &l.plates {
                let can = plate.choice == Answer::Strike && terms.refused.is_none();
                plate.draw(ui, k, can.then_some(self.up), self.cursor);
            }
        });
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::{
        altars::{Bargain, relic_gift},
        loot::NAME_MAX,
        relics::Relic,
    };

    const DT: f32 = 1.0 / 60.0;
    const WINDOWS: [(u32, u32); 9] = [
        (1280, 720),
        (1920, 1080),
        (2560, 1440),
        (3840, 2160),
        (1024, 768),
        (800, 480),
        (640, 320),
        (300, 900),
        (900, 300),
    ];

    /// The middle of the plate for `answer` in a window of `size`.
    pub(crate) fn plate_at(size: (u32, u32), terms: &Terms, answer: Answer) -> Vec2 {
        let ((w, h), k) = fitted(size, LEAST);
        let l = CardLayout::new(w, h, terms);
        let plate = l.plates.iter().find(|p| p.choice == answer).unwrap();
        plate.rect.center() * k
    }

    fn terms(bargain: Bargain, refused: Option<&str>) -> Terms {
        Terms {
            bargain,
            gift: bargain.def().gift.into(),
            price: bargain.def().price.into(),
            refused: refused.map(str::to_string),
        }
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

    /// A card on a window of `size` that has been up for a while.
    fn card(size: (u32, u32), terms: &Terms) -> AltarCard {
        let mut card = AltarCard::default();
        card.opened();
        card.draw(&mut Ui::new(size.0, size.1), terms);
        for _ in 0..30 {
            assert_eq!(card.update(terms, &InputState::default(), DT), None);
        }
        card
    }

    #[test]
    fn all_of_every_bargain_fits_on_the_card_at_any_window() {
        let all = Bargain::ALL
            .into_iter()
            .flat_map(|b| {
                [
                    terms(b, None),
                    terms(b, Some("It asks for at least 1000 coin")),
                ]
            })
            .chain(Relic::ALL.map(|relic| Terms {
                gift: relic_gift(relic),
                ..terms(Bargain::Relic, None)
            }))
            // The longest name a weapon may have.
            .chain([Terms {
                price: format!(
                    "The weapon in your hand: {}",
                    "Wm ".repeat(NAME_MAX / 3).trim()
                ),
                ..terms(
                    Bargain::Exchange,
                    Some("Nothing finer is made than what you hold"),
                )
            }]);
        for terms in all {
            for size in WINDOWS {
                let ((w, h), _) = fitted(size, LEAST);
                let l = CardLayout::new(w, h, &terms);
                let what = format!("{size:?} {terms:?}");
                let screen = Rect::new(0.0, 0.0, w as f32, h as f32);
                assert!(screen.encloses(&l.panel), "{what}");
                let mut parts = vec![l.rule, l.seal];
                parts.extend(l.lines.iter().map(|line| line.rect));
                parts.extend(l.plates.iter().map(|p| p.rect));
                for (i, a) in parts.iter().enumerate() {
                    assert!(l.panel.inset(16.0 * l.k).encloses(a), "{what}: {a:?}");
                    for b in &parts[..i] {
                        assert!(!a.overlaps(b), "{what}: {a:?} on {b:?}");
                    }
                }
                for p in &l.plates {
                    assert!(p.rect.encloses(&p.label.rect), "{what}");
                    assert!(!p.label.rect.overlaps(&p.key_box), "{what}");
                }
                let text: Vec<_> = l.lines.iter().map(|line| line.text.as_str()).collect();
                let text = text.join(" ");
                assert!(!text.contains(".."), "{what}: {text}");
                let def = terms.bargain.def();
                let refused = terms.refused.as_deref().unwrap_or_default();
                for told in [
                    def.name,
                    def.lasts.told(),
                    &terms.gift,
                    &terms.price,
                    refused,
                ] {
                    assert!(text.contains(told), "{what}: {text}");
                }
            }
        }
    }

    #[test]
    fn the_keys_and_the_plates_answer_at_any_window() {
        use Answer::{Strike, WalkAway};
        for terms in [
            terms(Bargain::Flesh, None),
            terms(Bargain::Purse, Some("It asks for at least 60 coin")),
        ] {
            for (key, want) in [
                (KeyCode::KeyE, Some(Strike)),
                (KeyCode::Enter, Some(Strike)),
                (KeyCode::NumpadEnter, Some(Strike)),
                (KeyCode::Escape, Some(WalkAway)),
                (KeyCode::Space, None),
                (KeyCode::KeyI, None),
            ] {
                let got = card((1280, 720), &terms).update(&terms, &press(key), DT);
                assert_eq!(got, want, "{key:?}");
            }
            for size in WINDOWS {
                for answer in [Strike, WalkAway] {
                    let at = plate_at(size, &terms, answer);
                    let mut card = card(size, &terms);
                    assert_eq!(card.update(&terms, &click(at), DT), Some(answer));
                    assert_eq!(card.hovered(), Some(answer), "{size:?}");
                }
                let mut card = card(size, &terms);
                assert_eq!(card.update(&terms, &click(Vec2::ONE), DT), None);
                assert_eq!(card.hovered(), None);
            }
        }
    }

    #[test]
    fn it_is_not_struck_until_it_has_been_up_a_moment() {
        let terms = terms(Bargain::Mark, None);
        let mut card = card((1280, 720), &terms);
        card.opened();
        let strike = plate_at((1280, 720), &terms, Answer::Strike);
        for input in [press(KeyCode::KeyE), press(KeyCode::Enter), click(strike)] {
            assert_eq!(card.update(&terms, &input, DT), None);
        }
        // Nobody is kept from walking away.
        let away = card.update(&terms, &press(KeyCode::Escape), DT);
        assert_eq!(away, Some(Answer::WalkAway));
    }
}
