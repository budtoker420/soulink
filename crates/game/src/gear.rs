//! The base pieces gear is made from: every helm, hood and robe, every
//! buckler and tome, every cloak, ring and charm, each one row in one table
//! ([`Base::def`]), and what sets each apart from the others that go in the
//! same place.
//!
//! A piece of gear is a base, a rarity and a roll (spec 4.5). The base
//! says what the thing is called and how it is made, and the make is a
//! trade: plate turns the most and gives nothing else, cloth turns little
//! and carries a bonus of its own. So a "Grim Hood" and a "Grim Helm" of
//! the same rarity are different things to find, and which is better
//! depends on who is wearing it.
//!
//! - **Armour** comes in four makes ([`Make`], itself a table): plate,
//!   mail, leather and cloth. Every armour slot has a base of each, and a
//!   few have an odd one more (a crown).
//! - **Off-hand pieces, what is worn on the back, and jewellery** have a
//!   few bases each, told apart by the armour they carry (a buckler against
//!   a tower shield) or by the attribute they favour (a tome against an
//!   orb).
//! - **Whose it is.** A base leans to the classes that lean on the
//!   attributes it is for ([`Base::suits`]): loot and the merchant mostly
//!   make what suits the class, as they do with weapons. Nothing stops
//!   anyone wearing any of it.
//!
//! The base is in the making only: the item keeps its name, its armour and
//! its bonuses, not which row it came from, so a save has nothing new to
//! write.
//!
//! To add a base: its variant in [`Base`] and in [`Base::ALL`], and its
//! row. Nothing else has to learn of it.

use crate::items::{Attribute, BackKind, Class, Item, ItemKind, OffHandKind, Slot};

/// How a piece of armour is made: what it trades of its armour for a bonus
/// of its own.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Make {
    Plate,
    Mail,
    Leather,
    Cloth,
}

/// Everything that is one make's own.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MakeDef {
    pub name: &'static str,
    /// How much armour a piece of it carries, against the slot's usual.
    pub armour: f32,
    /// The attributes it is made for: a class that leans on one of them
    /// mostly finds this make. Empty for a make that is anyone's.
    pub leans: &'static [Attribute],
}

impl Make {
    #[cfg(test)]
    pub const ALL: [Make; 4] = [Make::Plate, Make::Mail, Make::Leather, Make::Cloth];

    /// Its row. Mail is the measure: what a piece carried before there
    /// were makes. Plate carries a quarter more and nothing else; leather
    /// a fifth less and cloth two fifths less, each with a bonus of its
    /// own to make up for it (see [`BaseDef::own`]).
    pub const fn def(self) -> &'static MakeDef {
        match self {
            Self::Plate => &MakeDef {
                name: "Plate",
                armour: 1.25,
                leans: &[Attribute::Strength, Attribute::Vitality],
            },
            Self::Mail => &MakeDef {
                name: "Mail",
                armour: 1.0,
                leans: &[],
            },
            Self::Leather => &MakeDef {
                name: "Leather",
                armour: 0.8,
                leans: &[Attribute::Dexterity, Attribute::Agility],
            },
            Self::Cloth => &MakeDef {
                name: "Cloth",
                armour: 0.6,
                leans: &[Attribute::Intelligence, Attribute::Wisdom],
            },
        }
    }

    /// Whether it is too heavy for one who may wear nothing over leather
    /// (Well Disciplined, spec 4.6): plate and mail.
    pub fn is_heavy(self) -> bool {
        match self {
            Self::Plate | Self::Mail => true,
            Self::Leather | Self::Cloth => false,
        }
    }
}

/// What a base is a base of: where the piece goes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Piece {
    /// An armour piece for this armour slot.
    Armour(Slot),
    OffHand(OffHandKind),
    Back(BackKind),
    Amulet,
    Ring,
    Trinket,
}

impl Piece {
    /// The piece an item of `kind` is, if gear of its kind has bases: not a
    /// weapon (whose kinds are [`crate::weapons`]'), a torch, a lantern, a
    /// trophy, a consumable or a valuable.
    pub fn of(kind: &ItemKind) -> Option<Piece> {
        match *kind {
            ItemKind::Armour { slot, .. } => Some(Piece::Armour(slot)),
            ItemKind::OffHand {
                kind: OffHandKind::Torch,
                ..
            } => None,
            ItemKind::OffHand { kind, .. } => Some(Piece::OffHand(kind)),
            ItemKind::Back { kind, .. } => Some(Piece::Back(kind)),
            ItemKind::Amulet => Some(Piece::Amulet),
            ItemKind::Ring => Some(Piece::Ring),
            ItemKind::Trinket => Some(Piece::Trinket),
            ItemKind::Weapon { .. }
            | ItemKind::Trophy
            | ItemKind::Lantern
            | ItemKind::Consumable(_)
            | ItemKind::Valuable(_) => None,
        }
    }
}

/// A base piece: one thing gear is made as.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Base {
    // Head.
    Helm,
    Coif,
    Hood,
    Cowl,
    Crown,
    GreatHelm,
    KettleHat,
    Bascinet,
    Sallet,
    Skullcap,
    // Shoulders.
    Pauldrons,
    Spaulders,
    Epaulettes,
    Mantlet,
    Gorget,
    Aventail,
    Ailettes,
    Shawl,
    // Chest.
    Cuirass,
    Hauberk,
    Brigandine,
    Jerkin,
    Robe,
    Vestment,
    Breastplate,
    Haubergeon,
    Gambeson,
    Doublet,
    Habit,
    // Hands.
    Gauntlets,
    Bracers,
    Gloves,
    Wraps,
    Vambraces,
    Mitts,
    Cuffs,
    // Waist.
    Girdle,
    Fauld,
    Belt,
    Sash,
    Tassets,
    WarBelt,
    Baldric,
    Cincture,
    // Legs.
    Greaves,
    Chausses,
    Leggings,
    Breeches,
    Cuisses,
    Splints,
    Hose,
    Kilt,
    // Feet.
    Sabatons,
    Treads,
    Boots,
    Slippers,
    Sollerets,
    Buskins,
    Clogs,
    Sandals,
    // Shields.
    Buckler,
    Shield,
    TowerShield,
    Heater,
    KiteShield,
    Targe,
    Pavise,
    RoundShield,
    HideShield,
    // Foci.
    Skull,
    Tome,
    Orb,
    Censer,
    Grimoire,
    Candle,
    Bell,
    Mirror,
    Hourglass,
    Chalice,
    // The back.
    Cloak,
    Cape,
    Shroud,
    Mantle,
    Pelisse,
    Cope,
    Pelt,
    Quiver,
    ArrowCase,
    BoltCase,
    Sheaf,
    // The neck.
    Amulet,
    Talisman,
    Pendant,
    Torc,
    Locket,
    Choker,
    Rosary,
    Medallion,
    Collar,
    // The fingers.
    Ring,
    Band,
    Signet,
    Seal,
    Loop,
    Coil,
    ClawRing,
    Knuckle,
    // Trinkets.
    Idol,
    Charm,
    Relic,
    Fetish,
    Bauble,
    Totem,
    Harefoot,
    Knucklebones,
    Whistle,
    Vial,
    Compass,
    Dice,
    Key,
}

/// Everything that is one base's own.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BaseDef {
    /// What a piece of it is called, after its rarity's or its enchant's
    /// word: "Hood".
    pub name: &'static str,
    /// Where it goes.
    pub piece: Piece,
    /// How it is made, for armour; `None` for what is not armour.
    pub make: Option<Make>,
    /// How much armour it carries, against the usual for its piece and
    /// make: 1 for most. A buckler is light and a tower shield heavy.
    pub armour: f32,
    /// The attribute it favours: a piece of it always carries one bonus
    /// on this, beside what its rarity rolls. What plate gives up for its
    /// armour.
    pub own: Option<Attribute>,
    /// How often it is made, against the other bases for the same piece.
    pub weight: f32,
}

/// A row, written short: every field in the order [`BaseDef`] lists them,
/// so a row missing one does not compile.
macro_rules! row {
    ($name:expr, $piece:expr, $make:expr, $armour:expr, $own:expr, $weight:expr $(,)?) => {
        &BaseDef {
            name: $name,
            piece: $piece,
            make: $make,
            armour: $armour,
            own: $own,
            weight: $weight,
        }
    };
}

impl Base {
    /// Every base, in declaration order.
    pub const ALL: &[Base] = &[
        Base::Helm,
        Base::Coif,
        Base::Hood,
        Base::Cowl,
        Base::Crown,
        Base::GreatHelm,
        Base::KettleHat,
        Base::Bascinet,
        Base::Sallet,
        Base::Skullcap,
        Base::Pauldrons,
        Base::Spaulders,
        Base::Epaulettes,
        Base::Mantlet,
        Base::Gorget,
        Base::Aventail,
        Base::Ailettes,
        Base::Shawl,
        Base::Cuirass,
        Base::Hauberk,
        Base::Brigandine,
        Base::Jerkin,
        Base::Robe,
        Base::Vestment,
        Base::Breastplate,
        Base::Haubergeon,
        Base::Gambeson,
        Base::Doublet,
        Base::Habit,
        Base::Gauntlets,
        Base::Bracers,
        Base::Gloves,
        Base::Wraps,
        Base::Vambraces,
        Base::Mitts,
        Base::Cuffs,
        Base::Girdle,
        Base::Fauld,
        Base::Belt,
        Base::Sash,
        Base::Tassets,
        Base::WarBelt,
        Base::Baldric,
        Base::Cincture,
        Base::Greaves,
        Base::Chausses,
        Base::Leggings,
        Base::Breeches,
        Base::Cuisses,
        Base::Splints,
        Base::Hose,
        Base::Kilt,
        Base::Sabatons,
        Base::Treads,
        Base::Boots,
        Base::Slippers,
        Base::Sollerets,
        Base::Buskins,
        Base::Clogs,
        Base::Sandals,
        Base::Buckler,
        Base::Shield,
        Base::TowerShield,
        Base::Heater,
        Base::KiteShield,
        Base::Targe,
        Base::Pavise,
        Base::RoundShield,
        Base::HideShield,
        Base::Skull,
        Base::Tome,
        Base::Orb,
        Base::Censer,
        Base::Grimoire,
        Base::Candle,
        Base::Bell,
        Base::Mirror,
        Base::Hourglass,
        Base::Chalice,
        Base::Cloak,
        Base::Cape,
        Base::Shroud,
        Base::Mantle,
        Base::Pelisse,
        Base::Cope,
        Base::Pelt,
        Base::Quiver,
        Base::ArrowCase,
        Base::BoltCase,
        Base::Sheaf,
        Base::Amulet,
        Base::Talisman,
        Base::Pendant,
        Base::Torc,
        Base::Locket,
        Base::Choker,
        Base::Rosary,
        Base::Medallion,
        Base::Collar,
        Base::Ring,
        Base::Band,
        Base::Signet,
        Base::Seal,
        Base::Loop,
        Base::Coil,
        Base::ClawRing,
        Base::Knuckle,
        Base::Idol,
        Base::Charm,
        Base::Relic,
        Base::Fetish,
        Base::Bauble,
        Base::Totem,
        Base::Harefoot,
        Base::Knucklebones,
        Base::Whistle,
        Base::Vial,
        Base::Compass,
        Base::Dice,
        Base::Key,
    ];

    /// Its row.
    ///
    /// Armour: each slot has a base of each make, the leather one with
    /// Dexterity or Agility of its own and the cloth one Intelligence or
    /// Wisdom, the two attributes shared out so a class finds both across
    /// a kit. A crown is hardly armour at all and is seldom found. A
    /// brigandine is plate sewn into cloth: between mail and a cuirass. A
    /// vestment is a monk's: padded and bound as stout as mail, and what a
    /// Monk sets out in.
    ///
    /// A buckler gives up armour for the quickness it leaves the arm, a
    /// tower shield carries a third more than a shield and nothing else, a
    /// pavise more again and is seldom found; the light shields (a targe, a
    /// round shield, one of hide) each give something back. What is worn on
    /// the back trades the same way: a pelisse is lined and warm, a cope is
    /// for show and for prayer.
    /// Each focus, each piece of jewellery and each quiver favours an
    /// attribute, so there is one for every way a character is built.
    pub const fn def(self) -> &'static BaseDef {
        use Attribute::{Agility, Dexterity, Intelligence, Strength, Vitality, Wisdom};
        use Make::{Cloth, Leather, Mail, Plate};
        const HEAD: Piece = Piece::Armour(Slot::Head);
        const SHOULDERS: Piece = Piece::Armour(Slot::Shoulders);
        const CHEST: Piece = Piece::Armour(Slot::Chest);
        const HANDS: Piece = Piece::Armour(Slot::Hands);
        const WAIST: Piece = Piece::Armour(Slot::Waist);
        const LEGS: Piece = Piece::Armour(Slot::Legs);
        const FEET: Piece = Piece::Armour(Slot::Feet);
        const SHIELD: Piece = Piece::OffHand(OffHandKind::Shield);
        const FOCUS: Piece = Piece::OffHand(OffHandKind::Focus);
        const CLOAK: Piece = Piece::Back(BackKind::Cloak);
        const QUIVER: Piece = Piece::Back(BackKind::Quiver);
        match self {
            Self::Helm => row!("Helm", HEAD, Some(Plate), 1.0, None, 10.0),
            Self::Coif => row!("Coif", HEAD, Some(Mail), 1.0, None, 10.0),
            Self::Hood => row!("Hood", HEAD, Some(Leather), 1.0, Some(Agility), 10.0),
            Self::Cowl => row!("Cowl", HEAD, Some(Cloth), 1.0, Some(Intelligence), 10.0),
            Self::Crown => row!("Crown", HEAD, Some(Cloth), 0.6, Some(Wisdom), 3.0),
            Self::GreatHelm => row!("Great Helm", HEAD, Some(Plate), 1.12, None, 5.0),
            Self::KettleHat => row!("Kettle Hat", HEAD, Some(Mail), 0.95, None, 7.0),
            Self::Bascinet => row!("Bascinet", HEAD, Some(Mail), 1.1, None, 5.0),
            Self::Sallet => row!("Sallet", HEAD, Some(Plate), 0.92, None, 7.0),
            Self::Skullcap => row!("Skullcap", HEAD, Some(Leather), 1.0, Some(Dexterity), 8.0),

            Self::Pauldrons => row!("Pauldrons", SHOULDERS, Some(Plate), 1.0, None, 10.0),
            Self::Spaulders => row!("Spaulders", SHOULDERS, Some(Mail), 1.0, None, 10.0),
            Self::Epaulettes => row!(
                "Epaulettes",
                SHOULDERS,
                Some(Leather),
                1.0,
                Some(Dexterity),
                10.0,
            ),
            Self::Mantlet => row!("Mantlet", SHOULDERS, Some(Cloth), 1.0, Some(Wisdom), 10.0),
            Self::Gorget => row!("Gorget", SHOULDERS, Some(Plate), 0.95, None, 7.0),
            Self::Aventail => row!("Aventail", SHOULDERS, Some(Mail), 1.05, None, 7.0),
            Self::Ailettes => row!(
                "Ailettes",
                SHOULDERS,
                Some(Leather),
                1.0,
                Some(Agility),
                8.0
            ),
            Self::Shawl => row!(
                "Shawl",
                SHOULDERS,
                Some(Cloth),
                1.0,
                Some(Intelligence),
                8.0
            ),

            Self::Cuirass => row!("Cuirass", CHEST, Some(Plate), 1.0, None, 10.0),
            Self::Hauberk => row!("Hauberk", CHEST, Some(Mail), 1.0, None, 10.0),
            Self::Brigandine => row!("Brigandine", CHEST, Some(Mail), 1.12, None, 5.0),
            Self::Jerkin => row!("Jerkin", CHEST, Some(Leather), 1.0, Some(Dexterity), 10.0),
            Self::Robe => row!("Robe", CHEST, Some(Cloth), 1.0, Some(Intelligence), 10.0),
            Self::Vestment => row!("Vestment", CHEST, Some(Mail), 1.0, None, 5.0),
            Self::Breastplate => row!("Breastplate", CHEST, Some(Plate), 0.9, None, 7.0),
            Self::Haubergeon => row!("Haubergeon", CHEST, Some(Mail), 0.92, None, 6.0),
            Self::Gambeson => row!("Gambeson", CHEST, Some(Mail), 0.85, None, 5.0),
            Self::Doublet => row!("Doublet", CHEST, Some(Leather), 1.0, Some(Agility), 8.0),
            Self::Habit => row!("Habit", CHEST, Some(Cloth), 1.0, Some(Wisdom), 8.0),

            Self::Gauntlets => row!("Gauntlets", HANDS, Some(Plate), 1.0, None, 10.0),
            Self::Bracers => row!("Bracers", HANDS, Some(Mail), 1.0, None, 10.0),
            Self::Gloves => row!("Gloves", HANDS, Some(Leather), 1.0, Some(Dexterity), 10.0),
            Self::Wraps => row!("Wraps", HANDS, Some(Cloth), 1.0, Some(Wisdom), 10.0),
            Self::Vambraces => row!("Vambraces", HANDS, Some(Plate), 0.95, None, 7.0),
            Self::Mitts => row!("Mitts", HANDS, Some(Mail), 1.05, None, 7.0),
            Self::Cuffs => row!("Cuffs", HANDS, Some(Cloth), 1.0, Some(Intelligence), 8.0),

            Self::Girdle => row!("Girdle", WAIST, Some(Plate), 1.0, None, 10.0),
            Self::Fauld => row!("Fauld", WAIST, Some(Mail), 1.0, None, 10.0),
            Self::Belt => row!("Belt", WAIST, Some(Leather), 1.0, Some(Agility), 10.0),
            Self::Sash => row!("Sash", WAIST, Some(Cloth), 1.0, Some(Intelligence), 10.0),
            Self::Tassets => row!("Tassets", WAIST, Some(Plate), 0.95, None, 7.0),
            Self::WarBelt => row!("War Belt", WAIST, Some(Mail), 0.95, None, 7.0),
            Self::Baldric => row!("Baldric", WAIST, Some(Leather), 1.0, Some(Dexterity), 8.0),
            Self::Cincture => row!("Cincture", WAIST, Some(Cloth), 1.0, Some(Wisdom), 8.0),

            Self::Greaves => row!("Greaves", LEGS, Some(Plate), 1.0, None, 10.0),
            Self::Chausses => row!("Chausses", LEGS, Some(Mail), 1.0, None, 10.0),
            Self::Leggings => row!("Leggings", LEGS, Some(Leather), 1.0, Some(Agility), 10.0),
            Self::Breeches => row!("Breeches", LEGS, Some(Cloth), 1.0, Some(Wisdom), 10.0),
            Self::Cuisses => row!("Cuisses", LEGS, Some(Plate), 0.95, None, 7.0),
            Self::Splints => row!("Splints", LEGS, Some(Mail), 1.08, None, 6.0),
            Self::Hose => row!("Hose", LEGS, Some(Cloth), 1.0, Some(Intelligence), 8.0),
            Self::Kilt => row!("Kilt", LEGS, Some(Leather), 1.0, Some(Dexterity), 8.0),

            Self::Sabatons => row!("Sabatons", FEET, Some(Plate), 1.0, None, 10.0),
            Self::Treads => row!("Treads", FEET, Some(Mail), 1.0, None, 10.0),
            Self::Boots => row!("Boots", FEET, Some(Leather), 1.0, Some(Agility), 10.0),
            Self::Slippers => row!("Slippers", FEET, Some(Cloth), 1.0, Some(Intelligence), 10.0),
            Self::Sollerets => row!("Sollerets", FEET, Some(Plate), 0.95, None, 7.0),
            Self::Buskins => row!("Buskins", FEET, Some(Leather), 1.0, Some(Dexterity), 8.0),
            Self::Clogs => row!("Clogs", FEET, Some(Mail), 0.85, None, 5.0),
            Self::Sandals => row!("Sandals", FEET, Some(Cloth), 1.0, Some(Wisdom), 8.0),

            Self::Buckler => row!("Buckler", SHIELD, None, 0.7, Some(Dexterity), 8.0),
            Self::Shield => row!("Shield", SHIELD, None, 1.0, None, 12.0),
            Self::TowerShield => row!("Tower Shield", SHIELD, None, 1.3, None, 6.0),
            Self::Heater => row!("Heater", SHIELD, None, 1.05, None, 8.0),
            Self::KiteShield => row!("Kite Shield", SHIELD, None, 1.15, None, 7.0),
            Self::Targe => row!("Targe", SHIELD, None, 0.75, Some(Agility), 6.0),
            Self::Pavise => row!("Pavise", SHIELD, None, 1.4, None, 3.0),
            Self::RoundShield => row!("Round Shield", SHIELD, None, 0.85, Some(Strength), 7.0),
            Self::HideShield => row!("Hide Shield", SHIELD, None, 0.75, Some(Vitality), 6.0),

            Self::Skull => row!("Skull", FOCUS, None, 1.0, Some(Vitality), 8.0),
            Self::Tome => row!("Tome", FOCUS, None, 1.0, Some(Intelligence), 10.0),
            Self::Orb => row!("Orb", FOCUS, None, 1.0, Some(Wisdom), 10.0),
            Self::Censer => row!("Censer", FOCUS, None, 1.0, Some(Agility), 5.0),
            Self::Grimoire => row!("Grimoire", FOCUS, None, 1.0, Some(Intelligence), 7.0),
            Self::Candle => row!("Candle", FOCUS, None, 1.0, Some(Wisdom), 7.0),
            Self::Bell => row!("Bell", FOCUS, None, 1.0, Some(Strength), 4.0),
            Self::Mirror => row!("Mirror", FOCUS, None, 1.0, Some(Dexterity), 5.0),
            Self::Hourglass => row!("Hourglass", FOCUS, None, 1.0, Some(Agility), 5.0),
            Self::Chalice => row!("Chalice", FOCUS, None, 1.0, Some(Vitality), 7.0),

            Self::Cloak => row!("Cloak", CLOAK, None, 1.0, None, 12.0),
            Self::Cape => row!("Cape", CLOAK, None, 0.6, Some(Agility), 8.0),
            Self::Shroud => row!("Shroud", CLOAK, None, 0.6, Some(Wisdom), 8.0),
            Self::Mantle => row!("Mantle", CLOAK, None, 1.4, None, 6.0),
            Self::Pelisse => row!("Pelisse", CLOAK, None, 1.2, None, 7.0),
            Self::Cope => row!("Cope", CLOAK, None, 0.6, Some(Intelligence), 6.0),
            Self::Pelt => row!("Pelt", CLOAK, None, 0.7, Some(Vitality), 7.0),
            Self::Quiver => row!("Quiver", QUIVER, None, 1.0, Some(Dexterity), 10.0),
            Self::ArrowCase => row!("Arrow Case", QUIVER, None, 1.0, Some(Agility), 6.0),
            Self::BoltCase => row!("Bolt Case", QUIVER, None, 1.0, Some(Strength), 5.0),
            Self::Sheaf => row!("Sheaf", QUIVER, None, 1.0, Some(Dexterity), 6.0),

            Self::Amulet => row!("Amulet", Piece::Amulet, None, 1.0, Some(Vitality), 10.0),
            Self::Talisman => row!("Talisman", Piece::Amulet, None, 1.0, Some(Wisdom), 10.0),
            Self::Pendant => row!("Pendant", Piece::Amulet, None, 1.0, Some(Dexterity), 10.0),
            Self::Torc => row!("Torc", Piece::Amulet, None, 1.0, Some(Strength), 10.0),
            Self::Locket => row!("Locket", Piece::Amulet, None, 1.0, Some(Intelligence), 9.0),
            Self::Choker => row!("Choker", Piece::Amulet, None, 1.0, Some(Agility), 8.0),
            Self::Rosary => row!("Rosary", Piece::Amulet, None, 1.0, Some(Wisdom), 8.0),
            Self::Medallion => row!("Medallion", Piece::Amulet, None, 1.0, Some(Strength), 8.0),
            Self::Collar => row!("Collar", Piece::Amulet, None, 1.0, Some(Vitality), 7.0),

            Self::Ring => row!("Ring", Piece::Ring, None, 1.0, Some(Agility), 10.0),
            Self::Band => row!("Band", Piece::Ring, None, 1.0, Some(Strength), 10.0),
            Self::Signet => row!("Signet", Piece::Ring, None, 1.0, Some(Intelligence), 10.0),
            Self::Seal => row!("Seal", Piece::Ring, None, 1.0, Some(Vitality), 10.0),
            Self::Loop => row!("Loop", Piece::Ring, None, 1.0, Some(Dexterity), 10.0),
            Self::Coil => row!("Coil", Piece::Ring, None, 1.0, Some(Wisdom), 10.0),
            Self::ClawRing => row!("Claw Ring", Piece::Ring, None, 1.0, Some(Agility), 7.0),
            Self::Knuckle => row!("Knuckle", Piece::Ring, None, 1.0, Some(Strength), 6.0),

            Self::Idol => row!("Idol", Piece::Trinket, None, 1.0, Some(Strength), 10.0),
            Self::Charm => row!("Charm", Piece::Trinket, None, 1.0, Some(Agility), 10.0),
            Self::Relic => row!("Relic", Piece::Trinket, None, 1.0, Some(Wisdom), 10.0),
            Self::Fetish => row!("Fetish", Piece::Trinket, None, 1.0, Some(Vitality), 10.0),
            Self::Bauble => row!(
                "Bauble",
                Piece::Trinket,
                None,
                1.0,
                Some(Intelligence),
                10.0
            ),
            Self::Totem => row!("Totem", Piece::Trinket, None, 1.0, Some(Dexterity), 10.0),
            Self::Harefoot => row!("Harefoot", Piece::Trinket, None, 1.0, Some(Agility), 8.0),
            Self::Knucklebones => {
                row!("Knucklebones", Piece::Trinket, None, 1.0, Some(Wisdom), 8.0)
            }
            Self::Whistle => row!("Whistle", Piece::Trinket, None, 1.0, Some(Dexterity), 8.0),
            Self::Vial => row!("Vial", Piece::Trinket, None, 1.0, Some(Vitality), 8.0),
            Self::Compass => row!(
                "Compass",
                Piece::Trinket,
                None,
                1.0,
                Some(Intelligence),
                8.0
            ),
            Self::Dice => row!("Dice", Piece::Trinket, None, 1.0, Some(Dexterity), 8.0),
            Self::Key => row!("Key", Piece::Trinket, None, 1.0, Some(Strength), 8.0),
        }
    }

    /// Whether a piece of it is made by its rarity, as weapons are: the
    /// better the rarity, the finer and the better kept (`docs/ART.md`,
    /// 2.5). Armour and shields are; the rest are one thing whatever their
    /// rarity.
    pub fn graded(self) -> bool {
        matches!(
            self.def().piece,
            Piece::Armour(_) | Piece::OffHand(OffHandKind::Shield)
        )
    }

    pub fn name(self) -> &'static str {
        self.def().name
    }

    /// How much armour a piece of it carries, against the usual for where
    /// it goes: its make's share times its own.
    pub fn armour(self) -> f32 {
        let d = self.def();
        d.make.map_or(1.0, |m| m.def().armour) * d.armour
    }

    /// The attributes it is made for: its make's, and its own.
    fn leans(self) -> impl Iterator<Item = Attribute> {
        let d = self.def();
        d.make
            .map_or(&[][..], |m| m.def().leans)
            .iter()
            .copied()
            .chain(d.own)
    }

    /// Whether `class` is one this base is made for: it leans on one of
    /// the attributes the base is for, or the base is for none in
    /// particular (mail, a plain shield, a plain cloak). Loot and the
    /// merchant lean on this; nothing forbids wearing the rest.
    pub fn suits(self, class: Class) -> bool {
        let mut leans = self.leans().peekable();
        leans.peek().is_none() || leans.any(|a| class.primary_attributes().contains(&a))
    }

    /// Every base for `piece`, in [`Base::ALL`]'s order.
    pub fn of(piece: Piece) -> Vec<Base> {
        Self::ALL
            .iter()
            .copied()
            .filter(|b| b.def().piece == piece)
            .collect()
    }

    /// The base `item` was made as, read back from its name: every piece
    /// keeps its base's name in its own ("Grim Tower Shield of Ash"), so
    /// nothing more has to be saved to know its picture. A piece whose name
    /// says none of its bases (one from an older game) is the first of
    /// them. `None` for what has no bases.
    pub fn of_item(item: &Item) -> Option<Base> {
        let piece = Piece::of(&item.kind)?;
        let bases = || Self::ALL.iter().copied().filter(|b| b.def().piece == piece);
        named(&item.name, bases(), Base::name).or_else(|| bases().next())
    }
}

/// Which of `all` the item name `text` holds the name of, as whole words:
/// the longest, so a "Tower Shield" is not taken for a "Shield".
pub fn named<T: Copy>(
    text: &str,
    all: impl Iterator<Item = T>,
    name: impl Fn(T) -> &'static str,
) -> Option<T> {
    let holds = |word: &str| {
        text.match_indices(word).any(|(at, _)| {
            let clear = |c: Option<char>| c.is_none_or(|c| !c.is_alphanumeric());
            clear(text[..at].chars().next_back()) && clear(text[at + word.len()..].chars().next())
        })
    };
    all.filter(|&t| holds(name(t)))
        .max_by_key(|&t| name(t).len())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every piece gear is made as.
    fn pieces() -> Vec<Piece> {
        let mut out: Vec<Piece> = Slot::ARMOUR.into_iter().map(Piece::Armour).collect();
        out.extend([
            Piece::OffHand(OffHandKind::Shield),
            Piece::OffHand(OffHandKind::Focus),
            Piece::Back(BackKind::Cloak),
            Piece::Back(BackKind::Quiver),
            Piece::Amulet,
            Piece::Ring,
            Piece::Trinket,
        ]);
        out
    }

    #[test]
    fn all_holds_every_base_once() {
        for (i, &b) in Base::ALL.iter().enumerate() {
            assert!(!Base::ALL[i + 1..].contains(&b), "{b:?} twice");
        }
        // A variant left out of ALL would be made by nothing: this fails to
        // compile until a new one is counted here, and then fails until it
        // is in ALL.
        let counted = |b: Base| match b {
            Base::Helm
            | Base::Coif
            | Base::Hood
            | Base::Cowl
            | Base::Crown
            | Base::GreatHelm
            | Base::KettleHat
            | Base::Bascinet
            | Base::Sallet
            | Base::Skullcap => 10,
            Base::Pauldrons
            | Base::Spaulders
            | Base::Epaulettes
            | Base::Mantlet
            | Base::Gorget
            | Base::Aventail
            | Base::Ailettes
            | Base::Shawl => 8,
            Base::Cuirass
            | Base::Hauberk
            | Base::Brigandine
            | Base::Jerkin
            | Base::Robe
            | Base::Vestment
            | Base::Breastplate
            | Base::Haubergeon
            | Base::Gambeson
            | Base::Doublet
            | Base::Habit => 11,
            Base::Gauntlets
            | Base::Bracers
            | Base::Gloves
            | Base::Wraps
            | Base::Vambraces
            | Base::Mitts
            | Base::Cuffs => 7,
            Base::Girdle
            | Base::Fauld
            | Base::Belt
            | Base::Sash
            | Base::Tassets
            | Base::WarBelt
            | Base::Baldric
            | Base::Cincture => 8,
            Base::Greaves
            | Base::Chausses
            | Base::Leggings
            | Base::Breeches
            | Base::Cuisses
            | Base::Splints
            | Base::Hose
            | Base::Kilt => 8,
            Base::Sabatons
            | Base::Treads
            | Base::Boots
            | Base::Slippers
            | Base::Sollerets
            | Base::Buskins
            | Base::Clogs
            | Base::Sandals => 8,
            Base::Buckler
            | Base::Shield
            | Base::TowerShield
            | Base::Heater
            | Base::KiteShield
            | Base::Targe
            | Base::Pavise
            | Base::RoundShield
            | Base::HideShield => 9,
            Base::Skull
            | Base::Tome
            | Base::Orb
            | Base::Censer
            | Base::Grimoire
            | Base::Candle
            | Base::Bell
            | Base::Mirror
            | Base::Hourglass
            | Base::Chalice => 10,
            Base::Cloak
            | Base::Cape
            | Base::Shroud
            | Base::Mantle
            | Base::Pelisse
            | Base::Cope
            | Base::Pelt => 7,
            Base::Quiver | Base::ArrowCase | Base::BoltCase | Base::Sheaf => 4,
            Base::Amulet
            | Base::Talisman
            | Base::Pendant
            | Base::Torc
            | Base::Locket
            | Base::Choker
            | Base::Rosary
            | Base::Medallion
            | Base::Collar => 9,
            Base::Ring
            | Base::Band
            | Base::Signet
            | Base::Seal
            | Base::Loop
            | Base::Coil
            | Base::ClawRing
            | Base::Knuckle => 8,
            Base::Idol
            | Base::Charm
            | Base::Relic
            | Base::Fetish
            | Base::Bauble
            | Base::Totem
            | Base::Harefoot
            | Base::Knucklebones
            | Base::Whistle
            | Base::Vial
            | Base::Compass
            | Base::Dice
            | Base::Key => 13,
        };
        // Each base counts the bases of its own piece, itself included.
        for &b in Base::ALL {
            assert_eq!(Base::of(b.def().piece).len(), counted(b), "{b:?}");
        }
        let total: usize = pieces().into_iter().map(|p| Base::of(p).len()).sum();
        assert_eq!(total, Base::ALL.len());
    }

    #[test]
    fn rows_are_whole_and_apart() {
        for (i, &b) in Base::ALL.iter().enumerate() {
            let d = b.def();
            assert!(!d.name.is_empty() && d.name.is_ascii(), "{b:?}");
            assert!(d.weight > 0.0 && d.armour > 0.0, "{b:?}");
            for other in &Base::ALL[i + 1..] {
                assert_ne!(d.name, other.def().name, "{b:?} {other:?}");
            }
            // Only armour has a make, and all armour has one.
            assert_eq!(
                d.make.is_some(),
                matches!(d.piece, Piece::Armour(_)),
                "{b:?}"
            );
            if let Piece::Armour(slot) = d.piece {
                assert!(slot.is_armour(), "{b:?}");
            }
            // Names leave room for a word before and an ending after.
            assert!(d.name.len() <= 12, "{b:?}");
        }
    }

    #[test]
    fn every_piece_has_bases_and_one_for_every_class() {
        for piece in pieces() {
            let bases = Base::of(piece);
            assert!(bases.len() >= 2, "{piece:?}");
            for class in Class::ALL {
                // A quiver is the archer's and a focus the caster's; the
                // rest are for everyone.
                let anyones = !matches!(
                    piece,
                    Piece::Back(BackKind::Quiver) | Piece::OffHand(OffHandKind::Focus)
                );
                if anyones {
                    assert!(
                        bases.iter().any(|b| b.suits(class)),
                        "{piece:?} has nothing for a {class:?}"
                    );
                }
            }
        }
    }

    #[test]
    fn every_armour_slot_comes_in_every_make() {
        for slot in Slot::ARMOUR {
            for make in Make::ALL {
                assert!(
                    Base::of(Piece::Armour(slot))
                        .iter()
                        .any(|b| b.def().make == Some(make)),
                    "{slot:?} in {make:?}"
                );
            }
        }
    }

    #[test]
    fn a_make_trades_armour_for_a_bonus_of_its_own() {
        // The heavier the make the more it turns, and only what gives up
        // armour against mail carries a bonus of its own.
        let share = |m: Make| m.def().armour;
        assert!(share(Make::Plate) > share(Make::Mail));
        assert!(share(Make::Mail) > share(Make::Leather));
        assert!(share(Make::Leather) > share(Make::Cloth));
        assert_eq!(share(Make::Mail), 1.0);
        for &b in Base::ALL {
            let d = b.def();
            let Some(make) = d.make else { continue };
            match make {
                Make::Plate | Make::Mail => assert_eq!(d.own, None, "{b:?}"),
                Make::Leather | Make::Cloth => {
                    let own = d.own.unwrap_or_else(|| panic!("{b:?} gives nothing back"));
                    assert!(make.def().leans.contains(&own), "{b:?}");
                }
            }
        }
        // What is not armour and carries none (a focus, a quiver,
        // jewellery) always favours something.
        for &b in Base::ALL {
            let d = b.def();
            let bare = matches!(
                d.piece,
                Piece::OffHand(OffHandKind::Focus)
                    | Piece::Back(BackKind::Quiver)
                    | Piece::Amulet
                    | Piece::Ring
                    | Piece::Trinket
            );
            if bare {
                assert!(d.own.is_some(), "{b:?}");
            }
        }
    }

    #[test]
    fn each_class_finds_its_own_make_and_mail() {
        let makes = |class: Class| -> Vec<Make> {
            Make::ALL
                .into_iter()
                .filter(|m| {
                    Base::of(Piece::Armour(Slot::Chest))
                        .iter()
                        .any(|b| b.def().make == Some(*m) && b.suits(class))
                })
                .collect()
        };
        assert_eq!(makes(Class::Barbarian), [Make::Plate, Make::Mail]);
        assert_eq!(makes(Class::Ranger), [Make::Mail, Make::Leather]);
        assert_eq!(makes(Class::Mage), [Make::Mail, Make::Cloth]);
    }

    #[test]
    fn the_bases_of_a_piece_average_what_the_piece_carried_before() {
        // Weighted by how often each is made for a class that takes what
        // suits it four times in five, a slot's armour comes to about what
        // it was when every piece was the same: within a sixth either way.
        // (A Mage in cloth is under it and a Barbarian in plate over: that
        // is the point of the makes. The balance tests weigh each class.)
        for slot in Slot::ARMOUR {
            let bases = Base::of(Piece::Armour(slot));
            let total: f32 = bases.iter().map(|b| b.def().weight).sum();
            let mean: f32 = bases
                .iter()
                .map(|b| b.armour() * b.def().weight)
                .sum::<f32>()
                / total;
            assert!((0.83..=1.0).contains(&mean), "{slot:?}: {mean}");
        }
    }
}
