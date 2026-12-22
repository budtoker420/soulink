//! The weapons in their named forms ([`crate::forms`]): what each is
//! modelled as and how it is shown.
//!
//! A form is held exactly as its kind's plain model is (see
//! [`super::weapons`] and [`super::armoury`]): the grip on the origin, the
//! head up +Y, the flat of the blade to +-X and the edge that leads to -Z;
//! a bow and a crossbow in the off hand's way. So every pose, swing and
//! grip made for the kind fits every form of it.

use super::*;

/// Builds `form`.
pub(super) fn build(form: Form, art: &mut Art) {
    match form.kind() {
        WeaponKind::Sword => sword(art, SWORD_STEEL, SWORD_GUARD, SWORD_GRIP, true),
        WeaponKind::Axe => axe(art),
        WeaponKind::Mace => mace(art),
        WeaponKind::Greataxe => greataxe(art),
        WeaponKind::Bow => bow(art),
        WeaponKind::Staff => staff(art),
        WeaponKind::Wand => wand(art),
        WeaponKind::Quarterstaff => quarterstaff(art),
        WeaponKind::Spear => spear(art),
        WeaponKind::Warhammer => warhammer(art),
        WeaponKind::Crossbow => crossbow(art),
    }
}

/// How `form` is shown.
pub(super) fn look(form: Form) -> Look {
    Look::plain(match form.kind() {
        // Seen from above, shooting to the upper right.
        WeaponKind::Crossbow => IconView::new(180.0, 78.0, 45.0),
        _ => IconView::SLANT,
    })
}
