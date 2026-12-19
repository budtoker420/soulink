//! Training in [Town] (spec 4.1b, 4.6): the perks and skills each class can
//! learn, the level that makes each trainable, and paying the trainer to
//! learn one. Pure game logic; the screen is [`crate::trainer_ui`].
//!
//! [`crate::items::Character::perks`] is the character's own list: one
//! [`Perk`] for each entry of their class's [`catalogue`], in its order, kept
//! in line by [`refresh`].

// Seam: laid out for the Town; goes when the world is wired to it.
#![allow(dead_code)]

use crate::items::{Character, Class, Perk, PerkState};

/// One thing a trainer can teach.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PerkDef {
    pub name: &'static str,
    /// What it does, in a line for the trainer's screen.
    pub description: &'static str,
    /// The character level that makes it trainable.
    pub level: u32,
    /// What the trainer asks, in coin.
    pub price: u64,
}

/// Everything a character of `class` can learn, in the order it is shown.
pub fn catalogue(class: Class) -> &'static [PerkDef] {
    // Seam: stand-ins with no effect, so the trainer has something to show
    // until the real perks are written.
    const fn stand_in(name: &'static str, level: u32, price: u64) -> PerkDef {
        PerkDef {
            name,
            description: "Does nothing yet.",
            level,
            price,
        }
    }
    const BARBARIAN: [PerkDef; 3] = [
        stand_in("Thick Hide", 2, 120),
        stand_in("Heavy Hands", 4, 300),
        stand_in("Second Wind", 6, 600),
    ];
    const RANGER: [PerkDef; 3] = [
        stand_in("Steady Aim", 2, 120),
        stand_in("Light Feet", 4, 300),
        stand_in("Keen Eye", 6, 600),
    ];
    const MAGE: [PerkDef; 3] = [
        stand_in("Deep Well", 2, 120),
        stand_in("Quick Tongue", 4, 300),
        stand_in("Kindling", 6, 600),
    ];
    match class {
        Class::Barbarian => &BARBARIAN,
        Class::Ranger => &RANGER,
        Class::Mage => &MAGE,
    }
}

/// Brings `ch.perks` in line with their class's [`catalogue`] and their
/// level: one entry each, in order; what was trained stays trained, what
/// the level now allows becomes trainable. Call it for a new character and
/// after every level gained.
pub fn refresh(ch: &mut Character) {
    let defs = catalogue(ch.class);
    let trained: Vec<bool> = (0..defs.len())
        .map(|i| {
            ch.perks
                .get(i)
                .is_some_and(|p| p.state == PerkState::Trained)
        })
        .collect();
    ch.perks = defs
        .iter()
        .zip(trained)
        .map(|(def, trained)| Perk {
            name: def.name.to_string(),
            state: if trained {
                PerkState::Trained
            } else if ch.level >= def.level {
                PerkState::Trainable
            } else {
                PerkState::Locked(def.level)
            },
        })
        .collect();
}

/// Why the trainer would not teach something.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TrainError {
    /// The character has not reached the level for it.
    Locked(u32),
    /// Already learned.
    Trained,
    /// Not enough coin.
    CannotAfford,
    /// No such entry.
    Nothing,
}

impl TrainError {
    /// A line for the player.
    pub fn message(self) -> String {
        match self {
            TrainError::Locked(level) => format!("Come back at level {level}"),
            TrainError::Trained => "Already learned".to_string(),
            TrainError::CannotAfford => "Not enough coin".to_string(),
            TrainError::Nothing => "Nothing there".to_string(),
        }
    }
}

/// Pays the trainer for the `index`th entry of the character's class's
/// [`catalogue`] and learns it, for good. Nothing changes if it fails.
pub fn train(ch: &mut Character, index: usize) -> Result<(), TrainError> {
    refresh(ch);
    let def = catalogue(ch.class).get(index).ok_or(TrainError::Nothing)?;
    match ch.perks[index].state {
        PerkState::Trained => return Err(TrainError::Trained),
        PerkState::Locked(level) => return Err(TrainError::Locked(level)),
        PerkState::Trainable => {}
    }
    if ch.currency < def.price {
        return Err(TrainError::CannotAfford);
    }
    ch.currency -= def.price;
    ch.perks[index].state = PerkState::Trained;
    Ok(())
}
