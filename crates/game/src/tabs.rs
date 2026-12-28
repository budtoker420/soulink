//! The tabs along the top of the inventory and of the character's pages
//! ([`crate::inventory_ui`], [`crate::character_ui`]): the same four at the
//! same place on each, so that any is one click, or a few presses of Tab,
//! from any other.

use engine::{Ui, glam::Vec2};

use crate::{
    inventory_ui::{DIM_TEXT, Layout, Rect, SHEEN},
    shop_ui::draw_hover,
    trim,
};

/// One of the four pages.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tab {
    Inventory,
    Stats,
    Perks,
    Bonuses,
}

impl Tab {
    pub const ALL: [Tab; 4] = [Tab::Inventory, Tab::Stats, Tab::Perks, Tab::Bonuses];

    pub fn name(self) -> &'static str {
        match self {
            Tab::Inventory => "Inventory",
            Tab::Stats => "Stats",
            Tab::Perks => "Perks",
            Tab::Bonuses => "Bonuses",
        }
    }

    /// The next along, and from the last round to the first.
    pub fn next(self) -> Tab {
        Tab::ALL[(self as usize + 1) % Tab::ALL.len()]
    }

    /// Where it goes: over the left half of the screen, clear of the paper
    /// doll.
    pub fn rect(self, l: &Layout) -> Rect {
        l.d(32.0 + self as usize as f32 * 148.0, 22.0, 140.0, 28.0)
    }

    /// The one under `pos`.
    pub fn at(l: &Layout, pos: Vec2) -> Option<Tab> {
        Tab::ALL.into_iter().find(|t| t.rect(l).contains(pos))
    }
}

/// Draws the four, with `open` the page that is up and the mouse at `cursor`.
pub fn draw(ui: &mut Ui, l: &Layout, open: Tab, cursor: Option<Vec2>) {
    let (k, lt) = (l.k(), l.body());
    for tab in Tab::ALL {
        let r = tab.rect(l);
        trim::button(ui, r, k, tab == open);
        let color = if tab == open { SHEEN } else { DIM_TEXT };
        let c = r.center();
        let y = (c.y - lt.height() / 2.0).round();
        lt.draw_centered(ui, c.x, y, color, tab.name());
        if tab != open && cursor.is_some_and(|c| r.contains(c)) {
            draw_hover(ui, r, k);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_tabs_go_round_and_each_has_its_place() {
        let mut tab = Tab::Inventory;
        for next in [Tab::Stats, Tab::Perks, Tab::Bonuses, Tab::Inventory] {
            tab = tab.next();
            assert_eq!(tab, next);
        }
        for (w, h) in [(1280, 720), (1920, 1080), (2560, 1440)] {
            let l = Layout::new(w, h);
            for tab in Tab::ALL {
                let r = tab.rect(&l);
                assert_eq!(Tab::at(&l, r.center()), Some(tab));
                assert!(l.panel.encloses(&r) && r.bottom() < l.portrait.y);
                assert!(!r.overlaps(&l.doll) && !r.overlaps(&l.close));
                let wide = l.body().width(tab.name());
                assert!(wide < r.w - 8.0 * l.k(), "{} is cut", tab.name());
            }
        }
    }
}
