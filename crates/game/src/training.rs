//! Training in [Town] (spec 4.1b, 4.6): the perks and skills each class can
//! learn, the level that makes each trainable, and paying the trainer to
//! learn one. Pure game logic; the screen is [`crate::trainer_ui`].
//!
//! [`crate::items::Character::perks`] is the character's own list: one
//! [`Perk`] for each entry of their class's [`catalogue`], in its order, kept
//! in line by [`refresh`]. A brand-new character's list is empty (a level 1
//! character has nothing to show); it is filled the first time a level is
//! gained, and by [`refresh`] or [`train`] whenever they are called.
//!
//! A perk is passive: once trained it works for good, on numbers the fight
//! already has ([`Boons`]). An active skill ([`crate::skills`]) is learned
//! the same way, from a row of the same list that names it
//! ([`PerkDef::skill`]); [`skills`] says which a character has, by key.

use crate::{
    combat::{
        Attack, Weapon,
        rules::{By, Does, If, Rule, Twist, When, on},
    },
    items::{Character, Class, Perk, PerkState},
    poison::Lasting,
    relics::Relic,
    sigils::Sigil,
    skills::{SLOTS, Skill},
};

/// One thing a trainer can teach: everything about it in one row of its
/// class's [`catalogue`], what it does in play included.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PerkDef {
    /// The word a save knows it by: lower-case ASCII, no spaces. Never
    /// changed once shipped, or the files that learned it forget it.
    pub key: &'static str,
    pub name: &'static str,
    /// What it does, in a line for the trainer's screen.
    pub description: &'static str,
    /// The picture that stands for it, here and on the character sheet.
    pub sigil: Sigil,
    /// The character level that makes it trainable.
    pub level: u32,
    /// What the trainer asks, in coin.
    pub price: u64,
    /// What it does to the numbers once trained. A skill's row has none.
    pub effects: &'static [Effect],
    /// What it does in the fight besides, once trained: what it answers and
    /// how ([`crate::combat::rules`]). A skill's row has none.
    pub rules: &'static [Rule],
    /// The active skill it teaches, if it is one and not a perk: its name,
    /// description and sigil here are the skill's own
    /// ([`crate::skills::SkillDef`]).
    pub skill: Option<Skill>,
}

/// The row that teaches `skill`, under the save word `key`, trainable at
/// `level` for `price`.
const fn teaches(key: &'static str, skill: Skill, level: u32, price: u64) -> PerkDef {
    let def = skill.def();
    PerkDef {
        key,
        name: def.name,
        description: def.description,
        sigil: def.sigil,
        level,
        price,
        effects: &[],
        rules: &[],
        skill: Some(skill),
    }
}

/// What a perk does in play, as a share more (or, for the guard, less) of
/// something the fight already has.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Effect {
    /// Maximum health, as a share more.
    MaxHealth(f32),
    /// Maximum health in points more, counted with what Vitality gives and
    /// before any share.
    Health(f32),
    /// Maximum mana, as a share more.
    MaxMana(f32),
    /// Maximum stamina, in points more.
    MaxStamina(f32),
    /// Damage with melee weapons and bare hands, as a share more.
    MeleeDamage(f32),
    /// Damage with bows, as a share more.
    RangedDamage(f32),
    /// Damage with staves and wands, as a share more.
    SpellPower(f32),
    /// Speed with melee weapons, bare hands and bows, as a share more.
    AttackSpeed(f32),
    /// Speed of a bow's draw and loose, as a share more.
    RangedSpeed(f32),
    /// Speed of casting with a staff or wand, as a share more.
    CastSpeed(f32),
    /// Walking and running speed, as a share more.
    Movement(f32),
    /// How fast stamina comes back, as a share more.
    StaminaRegen(f32),
    /// How fast mana comes back, as a share more.
    ManaRegen(f32),
    /// The share of a blocked blow that gets through, as a share less.
    Guard(f32),
    /// How long what a Necromancer raises lasts, in seconds more.
    RaisedLife(f32),
    /// How long a skill is waited for, as a share less.
    Cooldown(f32),
    /// The damage of whoever fights beside the character, as a share more.
    Companions(f32),
    /// The damage of the character's poison and of the wounds they leave
    /// bleeding, as a share more.
    Poison(f32),
    /// How hard the character's blows wear at an enemy's footing, as a share
    /// more.
    Impact(f32),
    /// Damage with bare hands, in points more, before any share. Any of it
    /// firms a bare-handed guard as well ([`crate::derived::block_share`]).
    BareHands(f32),
    /// From how far off enemies notice the character, as a share less.
    Quiet(f32),
    /// What a health or a mana potion restores, as a share more.
    Potions(f32),
    /// Coin found, as a share more.
    Coin(f32),
    /// Experience earned, as a share more.
    Learning(f32),
    /// Health given back, by whatever gives it, as a share more.
    Healing(f32),
    /// The damage that gets past the guard and the armour, as a share more.
    Harm(f32),
    /// Luck with what is found in the dungeon, as a share more.
    Luck(f32),
}

/// The trainer's prices, by the level a perk needs: dearer the further on.
pub const PRICE_LEVEL_2: u64 = 150;
pub const PRICE_LEVEL_4: u64 = 550;
pub const PRICE_LEVEL_6: u64 = 1100;
pub const PRICE_LEVEL_9: u64 = 2800;
/// The levels that make a class's two skills trainable, and their prices:
/// each between the perks either side of it.
pub const SKILL_LEVELS: [u32; SLOTS] = [3, 7];
pub const SKILL_PRICES: [u64; SLOTS] = [300, 1700];

/// The levels past the last of those where a class has a pick: two perks at
/// one level, of which a character learns one, and the other is closed to
/// them for good ([`rival`]). And their prices.
pub const PICK_LEVELS: [u32; 4] = [11, 14, 17, 20];
pub const PICK_PRICES: [u64; 4] = [4000, 6500, 10_000, 15_000];

/// What the two perks of the `tier`th pick have in common: a row to fill in.
const fn pick(tier: usize) -> PerkDef {
    PerkDef {
        key: "",
        name: "",
        description: "",
        sigil: Sigil::ThickHide,
        level: PICK_LEVELS[tier],
        price: PICK_PRICES[tier],
        effects: &[],
        rules: &[],
        skill: None,
    }
}

/// The Barbarian: a heavy hitter but slow. Harder to bring down, harder
/// blows, wind for more of them, and a guard that holds.
const BARBARIAN: &[PerkDef] = &[
    PerkDef {
        key: "thick-hide",
        name: "Thick Hide",
        description: "15% more maximum health. A blow that takes a tenth of your health makes your next one 25% harder.",
        sigil: Sigil::ThickHide,
        level: 2,
        price: PRICE_LEVEL_2,
        effects: &[Effect::MaxHealth(0.15)],
        rules: &[Rule::On(on(When::HardHit, Does::Edge(0.25)))],
        skill: None,
    },
    teaches("whirl", Skill::Whirl, SKILL_LEVELS[0], SKILL_PRICES[0]),
    PerkDef {
        key: "heavy-hands",
        name: "Heavy Hands",
        description: "12% more damage with melee weapons and bare hands. Heavy blows leave the enemy bleeding.",
        sigil: Sigil::HeavyHands,
        level: 4,
        price: PRICE_LEVEL_4,
        effects: &[Effect::MeleeDamage(0.12)],
        rules: &[Rule::On(on(When::Landed, Does::Bleed(1)).by(By::Heavy))],
        skill: None,
    },
    PerkDef {
        key: "second-wind",
        name: "Second Wind",
        description: "Stamina comes back 35% faster. Breaking an enemy's footing gives back 12 stamina.",
        sigil: Sigil::SecondWind,
        level: 6,
        price: PRICE_LEVEL_6,
        effects: &[Effect::StaminaRegen(0.35)],
        rules: &[Rule::On(on(When::Broke, Does::Stamina(12.0)).every(0.5))],
        skill: None,
    },
    teaches("war-cry", Skill::WarCry, SKILL_LEVELS[1], SKILL_PRICES[1]),
    PerkDef {
        key: "bulwark",
        name: "Bulwark",
        description: "A blocked blow lets 40% less of its damage through, for a third of your stamina at most, and makes your next blow 15% harder.",
        sigil: Sigil::Bulwark,
        level: 9,
        price: PRICE_LEVEL_9,
        effects: &[Effect::Guard(0.4)],
        rules: &[
            Rule::Twist(Twist::Unbowed),
            Rule::On(on(When::Blocked, Does::Edge(0.15))),
        ],
        skill: None,
    },
    PerkDef {
        key: "earthshaker",
        name: "Earthshaker",
        description: "A heavy blow that breaks footing shakes everyone within 3 tiles.",
        sigil: Sigil::Earthshaker,
        rules: &[Rule::On(
            on(When::Broke, Does::Shake(3.0, 60.0))
                .by(By::Heavy)
                .every(0.2),
        )],
        ..pick(0)
    },
    PerkDef {
        key: "butcher",
        name: "Butcher",
        description: "A blow that kills a bleeding enemy heals 8% of your health.",
        sigil: Sigil::Butcher,
        rules: &[Rule::On(
            on(When::Slew, Does::Heal(0.08)).given(If::Bleeding),
        )],
        ..pick(0)
    },
    PerkDef {
        key: "drumbeat",
        name: "Drumbeat",
        description: "Staggering an enemy makes your skills ready a second sooner and gives back 5 stamina, once a second.",
        sigil: Sigil::Drumbeat,
        rules: &[
            Rule::On(on(When::Broke, Does::Hurry(1.0)).every(1.0)),
            Rule::On(on(When::Broke, Does::Stamina(5.0)).every(1.0)),
        ],
        ..pick(1)
    },
    PerkDef {
        key: "blood-price",
        name: "Blood Price",
        description: "Below half health your skills cost nothing.",
        sigil: Sigil::BloodPrice,
        rules: &[Rule::Twist(Twist::BloodPrice)],
        ..pick(1)
    },
    PerkDef {
        key: "last-stand",
        name: "Last Stand",
        description: "A blow that would kill leaves you at 1 health, warded. Once every 90 seconds.",
        sigil: Sigil::LastStand,
        rules: &[Rule::On(on(When::Brink, Does::Stand(0.2)).every(90.0))],
        ..pick(2)
    },
    PerkDef {
        key: "executioner",
        name: "Executioner",
        description: "Staggered enemies below a third of their health die to any blow, but for bosses.",
        sigil: Sigil::Executioner,
        rules: &[Rule::Slay(By::Any, [If::Staggered, If::Weak(1.0 / 3.0)])],
        ..pick(2)
    },
    PerkDef {
        key: "avalanche",
        name: "Avalanche",
        description: "A Whirl that strikes three or more is ready again in 2 seconds, and gives back a third of its stamina.",
        sigil: Sigil::Avalanche,
        rules: &[Rule::Twist(Twist::Avalanche)],
        ..pick(3)
    },
    PerkDef {
        key: "red-mist",
        name: "Red Mist",
        description: "Each bleeding enemy near you makes you 6% quicker and your blows 6% harder, to 24%.",
        sigil: Sigil::RedMist,
        rules: &[Rule::Twist(Twist::RedMist)],
        ..pick(3)
    },
];

/// The Ranger: excels with bows. Harder shots, quicker feet, a quicker
/// draw, and the wind to keep running.
const RANGER: &[PerkDef] = &[
    PerkDef {
        key: "steady-aim",
        name: "Steady Aim",
        description: "12% more damage with bows. 30% more to an enemy at full health.",
        sigil: Sigil::SteadyAim,
        level: 2,
        price: PRICE_LEVEL_2,
        effects: &[Effect::RangedDamage(0.12)],
        rules: &[Rule::More(By::Arrow, [If::Whole, If::Always], 0.3)],
        skill: None,
    },
    teaches("volley", Skill::Volley, SKILL_LEVELS[0], SKILL_PRICES[0]),
    PerkDef {
        key: "fleet-foot",
        name: "Fleet Foot",
        description: "Walks and runs 8% faster. A dodge makes your next hit 20% harder.",
        sigil: Sigil::FleetFoot,
        level: 4,
        price: PRICE_LEVEL_4,
        effects: &[Effect::Movement(0.08)],
        rules: &[Rule::On(on(When::Dodged, Does::Edge(0.2)))],
        skill: None,
    },
    PerkDef {
        key: "quick-draw",
        name: "Quick Draw",
        description: "Draws and looses a bow 12% faster. A kill quickens you by 25% for 2 seconds.",
        sigil: Sigil::QuickDraw,
        level: 6,
        price: PRICE_LEVEL_6,
        effects: &[Effect::RangedSpeed(0.12)],
        rules: &[Rule::On(on(When::Slew, Does::Quicken(0.25, 2.0)))],
        skill: None,
    },
    teaches(
        "piercing-shot",
        Skill::PiercingShot,
        SKILL_LEVELS[1],
        SKILL_PRICES[1],
    ),
    PerkDef {
        key: "long-wind",
        name: "Long Wind",
        description: "25 more maximum stamina. An arrow into a staggered enemy gives its stamina back.",
        sigil: Sigil::LongWind,
        level: 9,
        price: PRICE_LEVEL_9,
        effects: &[Effect::MaxStamina(25.0)],
        rules: &[Rule::On(
            on(When::Landed, Does::Stamina(crate::combat::ARROW_COST))
                .by(By::Arrow)
                .given(If::Staggered)
                // Quicker than any bow is drawn: a skill's arrows between
                // them do not give back more than it cost.
                .every(0.3),
        )],
        skill: None,
    },
    PerkDef {
        key: "barbed-arrows",
        name: "Barbed Arrows",
        description: "Arrows leave the enemy bleeding.",
        sigil: Sigil::BarbedArrows,
        rules: &[Rule::On(on(When::Landed, Does::Bleed(1)).by(By::Arrow))],
        ..pick(0)
    },
    PerkDef {
        key: "carry-through",
        name: "Carry Through",
        description: "An arrow that kills flies on into the next enemy.",
        sigil: Sigil::CarryThrough,
        rules: &[Rule::Twist(Twist::CarryThrough)],
        ..pick(0)
    },
    PerkDef {
        key: "pinning-shot",
        name: "Pinning Shot",
        description: "Arrows chill what they strike for 1.5 seconds.",
        sigil: Sigil::PinningShot,
        rules: &[Rule::On(on(When::Landed, Does::Chill(1.5)).by(By::Arrow))],
        ..pick(1)
    },
    PerkDef {
        key: "quarry",
        name: "Quarry",
        description: "An arrow into an elite or a boss at full health leaves a Death Mark for 8 seconds.",
        sigil: Sigil::Quarry,
        rules: &[Rule::On(
            on(When::Landed, Does::Mark(crate::combat::DEATH_MARK_TIME))
                .by(By::Arrow)
                .given(If::Big)
                .given(If::Whole),
        )],
        ..pick(1)
    },
    PerkDef {
        key: "full-quiver",
        name: "Full Quiver",
        description: "Volley looses five arrows.",
        sigil: Sigil::FullQuiver,
        rules: &[Rule::Twist(Twist::FullQuiver)],
        ..pick(2)
    },
    PerkDef {
        key: "through-and-through",
        name: "Through and Through",
        description: "A Piercing Shot hits 50% harder for each enemy it has gone through.",
        sigil: Sigil::ThroughAndThrough,
        rules: &[Rule::Twist(Twist::ThroughAndThrough)],
        ..pick(2)
    },
    PerkDef {
        key: "stillness",
        name: "Stillness",
        description: "After a second and a half standing still, your next arrow goes through everyone, half as hard again.",
        sigil: Sigil::Stillness,
        rules: &[Rule::Twist(Twist::Stillness)],
        ..pick(3)
    },
    PerkDef {
        key: "skirmisher",
        name: "Skirmisher",
        description: "A blow dodged looses an arrow at whoever struck.",
        sigil: Sigil::Skirmisher,
        rules: &[Rule::On(on(When::Slipped, Does::Loose).every(0.5))],
        ..pick(3)
    },
];

/// The Mage: a master of magic but physically incapable. Every perk is
/// magic.
const MAGE: &[PerkDef] = &[
    PerkDef {
        key: "deep-well",
        name: "Deep Well",
        description: "25% more maximum mana. With more than three quarters of it left, spells deal 15% more.",
        sigil: Sigil::DeepWell,
        level: 2,
        price: PRICE_LEVEL_2,
        effects: &[Effect::MaxMana(0.25)],
        rules: &[Rule::More(By::Magic, [If::Mana(0.75), If::Always], 0.15)],
        skill: None,
    },
    teaches("nova", Skill::Nova, SKILL_LEVELS[0], SKILL_PRICES[0]),
    PerkDef {
        key: "quick-tongue",
        name: "Quick Tongue",
        description: "Casts with a staff or wand 12% faster. A kill by magic quickens you by 20% for 2 seconds.",
        sigil: Sigil::QuickTongue,
        level: 4,
        price: PRICE_LEVEL_4,
        effects: &[Effect::CastSpeed(0.12)],
        rules: &[Rule::On(
            on(When::Slew, Does::Quicken(0.2, 2.0)).by(By::Magic),
        )],
        skill: None,
    },
    PerkDef {
        key: "wellspring",
        name: "Wellspring",
        description: "Mana comes back 50% faster. A blow dodged gives back 10 mana.",
        sigil: Sigil::Wellspring,
        level: 6,
        price: PRICE_LEVEL_6,
        effects: &[Effect::ManaRegen(0.5)],
        rules: &[Rule::On(on(When::Slipped, Does::Mana(10.0)))],
        skill: None,
    },
    teaches("blink", Skill::Blink, SKILL_LEVELS[1], SKILL_PRICES[1]),
    PerkDef {
        key: "arcane-mastery",
        name: "Arcane Mastery",
        description: "15% more damage with staves and wands. Bolts chill what they strike for 2 seconds.",
        sigil: Sigil::ArcaneMastery,
        level: 9,
        price: PRICE_LEVEL_9,
        effects: &[Effect::SpellPower(0.15)],
        rules: &[Rule::On(on(When::Landed, Does::Chill(2.0)).by(By::Bolt))],
        skill: None,
    },
    PerkDef {
        key: "shatter",
        name: "Shatter",
        description: "A chilled enemy bursts as it dies.",
        sigil: Sigil::Shatter,
        rules: &[Rule::On(
            on(When::Slew, Does::Burst(1.5, 0.6)).given(If::Chilled),
        )],
        ..pick(0)
    },
    PerkDef {
        key: "glass-skin",
        name: "Glass Skin",
        description: "A third of what a blow would cost you is paid in mana.",
        sigil: Sigil::GlassSkin,
        rules: &[Rule::Twist(Twist::GlassSkin)],
        ..pick(0)
    },
    PerkDef {
        key: "echo",
        name: "Echo",
        description: "Every fifth bolt is cast twice.",
        sigil: Sigil::Echo,
        rules: &[Rule::Twist(Twist::Echo)],
        ..pick(1)
    },
    PerkDef {
        key: "overchannel",
        name: "Overchannel",
        description: "The less mana you have, the harder your spells, to 30%. With none left, bolts cost health instead.",
        sigil: Sigil::Overchannel,
        rules: &[Rule::Twist(Twist::Overchannel)],
        ..pick(1)
    },
    PerkDef {
        key: "afterimage",
        name: "Afterimage",
        description: "Blink leaves a Nova where you stood, a third as hard.",
        sigil: Sigil::Afterimage,
        rules: &[Rule::Twist(Twist::Afterimage)],
        ..pick(2)
    },
    PerkDef {
        key: "deep-freeze",
        name: "Deep Freeze",
        description: "Nova chills for 4 seconds. Those already chilled it staggers, and hits half as hard again.",
        sigil: Sigil::DeepFreeze,
        rules: &[
            Rule::On(
                on(When::Landed, Does::Stagger)
                    .by(By::Skill(Skill::Nova))
                    .given(If::Chilled),
            ),
            Rule::More(By::Skill(Skill::Nova), [If::Chilled, If::Always], 0.5),
            Rule::On(on(When::Landed, Does::Chill(4.0)).by(By::Skill(Skill::Nova))),
        ],
        ..pick(2)
    },
    PerkDef {
        key: "spellstorm",
        name: "Spellstorm",
        description: "A skill makes your next three bolts free, and quickens you by 25% for 3 seconds.",
        sigil: Sigil::Spellstorm,
        rules: &[
            Rule::On(on(When::Used, Does::Free(3))),
            Rule::On(on(When::Used, Does::Quicken(0.25, 3.0))),
        ],
        ..pick(3)
    },
    PerkDef {
        key: "still-waters",
        name: "Still Waters",
        description: "After a second and a half standing still, a staff's blast is twice as wide.",
        sigil: Sigil::StillWaters,
        rules: &[Rule::Twist(Twist::StillWaters)],
        ..pick(3)
    },
];

/// The Monk: tanky, with limited weaponry. Harder to bring down, harder
/// blows from the staff or the fists, lighter feet, and a guard that does
/// not give. Between them, a blow that drives its mark back and a few
/// breaths of taking blows to send their force back with it.
const MONK: &[PerkDef] = &[
    PerkDef {
        key: "stone-body",
        name: "Stone Body",
        description: "12% more maximum health. A parry wards you for 6% of your health.",
        sigil: Sigil::StoneBody,
        level: 2,
        price: PRICE_LEVEL_2,
        effects: &[Effect::MaxHealth(0.12)],
        rules: &[Rule::On(on(When::Parried, Does::Ward(0.06)))],
        skill: None,
    },
    teaches(
        "palm-strike",
        Skill::PalmStrike,
        SKILL_LEVELS[0],
        SKILL_PRICES[0],
    ),
    PerkDef {
        key: "open-palm",
        name: "Open Palm",
        description: "10% more damage with melee weapons and bare hands. The third blow of a chain hurls its mark, and it slams into what it meets.",
        sigil: Sigil::OpenPalm,
        level: 4,
        price: PRICE_LEVEL_4,
        effects: &[Effect::MeleeDamage(0.1)],
        rules: &[Rule::On(on(When::Landed, Does::Hurl).by(By::Finisher))],
        skill: None,
    },
    PerkDef {
        key: "light-step",
        name: "Light Step",
        description: "Walks and runs 6% faster. A blow dodged quickens you by 20% for 3 seconds.",
        sigil: Sigil::LightStep,
        level: 6,
        price: PRICE_LEVEL_6,
        effects: &[Effect::Movement(0.06)],
        rules: &[Rule::On(on(When::Slipped, Does::Quicken(0.2, 3.0)))],
        skill: None,
    },
    teaches(
        "iron-body",
        Skill::IronBody,
        SKILL_LEVELS[1],
        SKILL_PRICES[1],
    ),
    PerkDef {
        key: "unmoved",
        name: "Unmoved",
        description: "A blocked blow lets 35% less of its damage through, for a third of your stamina at most. A sixth of it goes into your next swing.",
        sigil: Sigil::Unmoved,
        level: 9,
        price: PRICE_LEVEL_9,
        effects: &[Effect::Guard(0.35)],
        rules: &[
            Rule::Twist(Twist::Unbowed),
            Rule::On(on(When::Blocked, Does::Store(1.0 / 6.0))),
        ],
        skill: None,
    },
    PerkDef {
        key: "returning-tide",
        name: "Returning Tide",
        description: "A shot you parry flies back at whoever loosed it.",
        sigil: Sigil::ReturningTide,
        rules: &[Rule::Twist(Twist::ReturningTide)],
        ..pick(0)
    },
    PerkDef {
        key: "rooted",
        name: "Rooted",
        description: "After a second and a half standing still, a block costs half the stamina.",
        sigil: Sigil::Rooted,
        rules: &[Rule::Twist(Twist::Rooted)],
        ..pick(0)
    },
    PerkDef {
        key: "hundred-hands",
        name: "Hundred Hands",
        description: "Every hit makes Palm Strike ready 0.3 seconds sooner, and gives back 3 stamina.",
        sigil: Sigil::HundredHands,
        rules: &[
            Rule::On(on(When::Connected, Does::Sooner(Skill::PalmStrike, 0.3))),
            Rule::On(on(When::Connected, Does::Stamina(3.0))),
        ],
        ..pick(1)
    },
    PerkDef {
        key: "pressure-point",
        name: "Pressure Point",
        description: "Palm Strike leaves a Death Mark for 8 seconds.",
        sigil: Sigil::PressurePoint,
        rules: &[Rule::On(
            on(When::Landed, Does::Mark(8.0)).by(By::Skill(Skill::PalmStrike)),
        )],
        ..pick(1)
    },
    PerkDef {
        key: "falling-stones",
        name: "Falling Stones",
        description: "An enemy slammed bursts the ground, and all near it are struck.",
        sigil: Sigil::FallingStones,
        rules: &[Rule::Twist(Twist::FallingStones)],
        ..pick(2)
    },
    PerkDef {
        key: "empty-vessel",
        name: "Empty Vessel",
        description: "As Iron Body ends, half of what it holds heals you.",
        sigil: Sigil::EmptyVessel,
        rules: &[Rule::Twist(Twist::EmptyVessel)],
        ..pick(2)
    },
    PerkDef {
        key: "perfect-moment",
        name: "Perfect Moment",
        description: "A parry makes Palm Strike ready, and your next blow 40% harder. Once every 6 seconds.",
        sigil: Sigil::PerfectMoment,
        rules: &[
            Rule::On(on(When::Parried, Does::Ready(Skill::PalmStrike, 0.0)).every(6.0)),
            Rule::On(on(When::Parried, Does::Edge(0.4)).every(6.0)),
        ],
        ..pick(3)
    },
    PerkDef {
        key: "mountain",
        name: "Mountain",
        description: "Whoever strikes you in Iron Body loses their footing.",
        sigil: Sigil::Mountain,
        rules: &[Rule::On(on(When::Struck, Does::Stagger).given(If::Iron))],
        ..pick(3)
    },
];

/// The Apprentice: a master of one. Nothing given, everything practised: a little of
/// each thing a fight asks for. Between them, the one stroke it has drilled
/// and a while in which its own weapon costs nothing.
const APPRENTICE: &[PerkDef] = &[
    PerkDef {
        key: "hard-knocks",
        name: "Hard Knocks",
        description: "12% more maximum health. Being hurt makes your skills ready a second sooner, once a second.",
        sigil: Sigil::HardKnocks,
        level: 2,
        price: PRICE_LEVEL_2,
        effects: &[Effect::MaxHealth(0.12)],
        rules: &[Rule::On(on(When::Hurt, Does::Hurry(1.0)).every(1.0))],
        skill: None,
    },
    teaches(
        "master-stroke",
        Skill::MasterStroke,
        SKILL_LEVELS[0],
        SKILL_PRICES[0],
    ),
    PerkDef {
        key: "by-rote",
        name: "By Rote",
        description: "8% more damage with every kind of weapon. Every fourth hit in a row deals 40% more.",
        sigil: Sigil::ByRote,
        level: 4,
        price: PRICE_LEVEL_4,
        effects: &[
            Effect::MeleeDamage(0.08),
            Effect::RangedDamage(0.08),
            Effect::SpellPower(0.08),
        ],
        rules: &[Rule::More(By::Any, [If::Nth(4), If::Always], 0.4)],
        skill: None,
    },
    PerkDef {
        key: "long-hours",
        name: "Long Hours",
        description: "Stamina and mana come back 30% faster. A kill with your own weapon gives back 8 of each.",
        sigil: Sigil::LongHours,
        level: 6,
        price: PRICE_LEVEL_6,
        effects: &[Effect::StaminaRegen(0.3), Effect::ManaRegen(0.3)],
        rules: &[
            Rule::On(on(When::Slew, Does::Stamina(8.0)).given(If::Own)),
            Rule::On(on(When::Slew, Does::Mana(8.0)).given(If::Own)),
        ],
        skill: None,
    },
    teaches(
        "second-nature",
        Skill::SecondNature,
        SKILL_LEVELS[1],
        SKILL_PRICES[1],
    ),
    PerkDef {
        key: "masterpiece",
        name: "Masterpiece",
        description: "12% more damage with every kind of weapon. A Master Stroke that kills is ready again in 2 seconds.",
        sigil: Sigil::Masterpiece,
        level: 9,
        price: PRICE_LEVEL_9,
        effects: &[
            Effect::MeleeDamage(0.12),
            Effect::RangedDamage(0.12),
            Effect::SpellPower(0.12),
        ],
        rules: &[Rule::On(
            on(When::Slew, Does::Ready(Skill::MasterStroke, 2.0))
                .by(By::Skill(Skill::MasterStroke)),
        )],
        skill: None,
    },
    PerkDef {
        key: "measured-blow",
        name: "Measured Blow",
        description: "A Master Stroke against the staggered lands half as hard again, and gives its stamina back.",
        sigil: Sigil::MeasuredBlow,
        rules: &[
            Rule::More(
                By::Skill(Skill::MasterStroke),
                [If::Staggered, If::Always],
                0.5,
            ),
            Rule::On(
                on(When::Landed, Does::Stamina(15.0))
                    .by(By::Skill(Skill::MasterStroke))
                    .given(If::Staggered)
                    .every(0.5),
            ),
        ],
        ..pick(0)
    },
    PerkDef {
        key: "opening-move",
        name: "Opening Move",
        description: "A Master Stroke on an enemy at full health lands half as hard again, and staggers it.",
        sigil: Sigil::OpeningMove,
        rules: &[
            Rule::More(By::Skill(Skill::MasterStroke), [If::Whole, If::Always], 0.5),
            Rule::On(
                on(When::Landed, Does::Stagger)
                    .by(By::Skill(Skill::MasterStroke))
                    .given(If::Whole),
            ),
        ],
        ..pick(0)
    },
    PerkDef {
        key: "muscle-memory",
        name: "Muscle Memory",
        description: "A skill quickens you by 25% for 3 seconds.",
        sigil: Sigil::MuscleMemory,
        rules: &[Rule::On(on(When::Used, Does::Quicken(0.25, 3.0)))],
        ..pick(1)
    },
    PerkDef {
        key: "unbroken",
        name: "Unbroken",
        description: "20% more damage once 5 seconds have passed since you were last hurt.",
        sigil: Sigil::Unbroken,
        rules: &[Rule::More(By::Any, [If::Unhurt(5.0), If::Always], 0.2)],
        ..pick(1)
    },
    PerkDef {
        key: "echoing-stroke",
        name: "Echoing Stroke",
        description: "A Master Stroke lands again a moment later, half as hard.",
        sigil: Sigil::EchoingStroke,
        rules: &[Rule::Twist(Twist::EchoingStroke)],
        ..pick(2)
    },
    PerkDef {
        key: "wide-lesson",
        name: "Wide Lesson",
        description: "A Master Stroke bursts where it lands.",
        sigil: Sigil::WideLesson,
        rules: &[Rule::On(
            on(When::Landed, Does::Burst(1.5, 0.15))
                .by(By::Skill(Skill::MasterStroke))
                .every(0.5),
        )],
        ..pick(2)
    },
    PerkDef {
        key: "flow-state",
        name: "Flow State",
        description: "Every hit makes Second Nature last half a second longer, to 3 seconds more, and quickens you by 25%.",
        sigil: Sigil::FlowState,
        rules: &[Rule::Twist(Twist::FlowState)],
        ..pick(3)
    },
    PerkDef {
        key: "perfected",
        name: "Perfected",
        description: "A Master Stroke leaves a Death Mark for 5 seconds, and kills outright below a quarter of health. Not bosses.",
        sigil: Sigil::Perfected,
        rules: &[
            Rule::On(on(When::Landed, Does::Mark(5.0)).by(By::Skill(Skill::MasterStroke))),
            Rule::Slay(By::Skill(Skill::MasterStroke), [If::Weak(0.25), If::Always]),
        ],
        ..pick(3)
    },
];

/// The Necromancer: reanimates the dead. A deeper well, a quicker rite, and a body
/// half given over already. Between them, a mark on the one who is to get
/// up and the unbinding of all who have.
const NECROMANCER: &[PerkDef] = &[
    PerkDef {
        key: "grave-cold",
        name: "Grave Cold",
        description: "15% more maximum health. When any of the raised fall or are unbound, 5% of your health comes back.",
        sigil: Sigil::GraveCold,
        level: 2,
        price: PRICE_LEVEL_2,
        effects: &[Effect::MaxHealth(0.15)],
        rules: &[Rule::On(on(When::RaisedFell, Does::Heal(0.05)).every(0.5))],
        skill: None,
    },
    teaches(
        "death-mark",
        Skill::DeathMark,
        SKILL_LEVELS[0],
        SKILL_PRICES[0],
    ),
    PerkDef {
        key: "last-rites",
        name: "Last Rites",
        description: "What you raise fights on for 5 more seconds. One whose time runs out bursts, half as hard as unbound.",
        sigil: Sigil::LastRites,
        level: 4,
        price: PRICE_LEVEL_4,
        effects: &[Effect::RaisedLife(5.0)],
        rules: &[Rule::Twist(Twist::LastRites)],
        skill: None,
    },
    PerkDef {
        key: "black-well",
        name: "Black Well",
        description: "30% more maximum mana. A kill by the raised gives you 10 mana.",
        sigil: Sigil::BlackWell,
        level: 6,
        price: PRICE_LEVEL_6,
        effects: &[Effect::MaxMana(0.3)],
        rules: &[Rule::On(on(When::RaisedSlew, Does::Mana(10.0)))],
        skill: None,
    },
    teaches("unbind", Skill::Unbind, SKILL_LEVELS[1], SKILL_PRICES[1]),
    PerkDef {
        key: "black-tongue",
        name: "Black Tongue",
        description: "15% more damage with staves and wands. Bolts poison whoever bears your Death Mark, and hit them 25% harder.",
        sigil: Sigil::BlackTongue,
        level: 9,
        price: PRICE_LEVEL_9,
        effects: &[Effect::SpellPower(0.15)],
        rules: &[
            Rule::More(By::Bolt, [If::Marked, If::Always], 0.25),
            Rule::On(
                on(When::Landed, Does::Poison(2))
                    .by(By::Bolt)
                    .given(If::Marked),
            ),
        ],
        skill: None,
    },
    PerkDef {
        key: "legion",
        name: "Legion",
        description: "One more of the raised may stand, and your kills rise half again as often.",
        sigil: Sigil::Legion,
        rules: &[Rule::Twist(Twist::Legion)],
        ..pick(0)
    },
    PerkDef {
        key: "champion",
        name: "Champion",
        description: "Only one may stand, with three times the health and blows three times as hard.",
        sigil: Sigil::Champion,
        rules: &[Rule::Twist(Twist::Champion)],
        ..pick(0)
    },
    PerkDef {
        key: "blood-tithe",
        name: "Blood Tithe",
        description: "A quarter of what the raised deal heals you.",
        sigil: Sigil::BloodTithe,
        rules: &[Rule::Twist(Twist::BloodTithe)],
        ..pick(1)
    },
    PerkDef {
        key: "grave-rot",
        name: "Grave Rot",
        description: "The blows of the raised poison.",
        sigil: Sigil::GraveRot,
        rules: &[Rule::On(on(When::RaisedHit, Does::Poison(2)))],
        ..pick(1)
    },
    PerkDef {
        key: "scapegoat",
        name: "Scapegoat",
        description: "A blow that would kill leaves you at 1 health and fells one of the raised. Once every 60 seconds.",
        sigil: Sigil::Scapegoat,
        rules: &[Rule::On(
            on(When::Brink, Does::Scapegoat)
                .given(If::Attended)
                .every(60.0),
        )],
        ..pick(2)
    },
    PerkDef {
        key: "no-rest",
        name: "No Rest",
        description: "Whatever Unbind kills rises, as long as there is room for it.",
        sigil: Sigil::NoRest,
        rules: &[Rule::Twist(Twist::NoRest)],
        ..pick(2)
    },
    PerkDef {
        key: "second-burial",
        name: "Second Burial",
        description: "One of those you unbind gets up once more, with half its health.",
        sigil: Sigil::SecondBurial,
        rules: &[Rule::Twist(Twist::SecondBurial)],
        ..pick(3)
    },
    PerkDef {
        key: "procession",
        name: "Procession",
        description: "Each kill by the raised keeps all of them up 5 seconds longer.",
        sigil: Sigil::Procession,
        rules: &[Rule::Twist(Twist::Procession)],
        ..pick(3)
    },
];

/// The Swashbuckler: excels with blades. Quick feet, a sharp edge, and the wind to keep
/// both going. Between them, a dash behind the point and the blade held
/// up to answer whoever strikes at it.
const SWASHBUCKLER: &[PerkDef] = &[
    PerkDef {
        key: "sea-legs",
        name: "Sea Legs",
        description: "Walks and runs 6% faster. A dodge does not break the chain.",
        sigil: Sigil::SeaLegs,
        level: 2,
        price: PRICE_LEVEL_2,
        effects: &[Effect::Movement(0.06)],
        rules: &[Rule::Twist(Twist::SeaLegs)],
        skill: None,
    },
    teaches("lunge", Skill::Lunge, SKILL_LEVELS[0], SKILL_PRICES[0]),
    PerkDef {
        key: "cut-and-thrust",
        name: "Cut and Thrust",
        description: "10% more damage with melee weapons and bare hands. The third blow of a chain leaves the enemy bleeding.",
        sigil: Sigil::CutAndThrust,
        level: 4,
        price: PRICE_LEVEL_4,
        effects: &[Effect::MeleeDamage(0.1)],
        rules: &[Rule::On(on(When::Landed, Does::Bleed(1)).by(By::Finisher))],
        skill: None,
    },
    PerkDef {
        key: "full-sails",
        name: "Full Sails",
        description: "25 more maximum stamina. A parry gives back 15 stamina.",
        sigil: Sigil::FullSails,
        level: 6,
        price: PRICE_LEVEL_6,
        effects: &[Effect::MaxStamina(25.0)],
        rules: &[Rule::On(on(When::Parried, Does::Stamina(15.0)))],
        skill: None,
    },
    teaches("en-garde", Skill::EnGarde, SKILL_LEVELS[1], SKILL_PRICES[1]),
    PerkDef {
        key: "turned-blade",
        name: "Turned Blade",
        description: "A blocked blow lets 35% less of its damage through. A parry quickens you by 25% for 2 seconds.",
        sigil: Sigil::TurnedBlade,
        level: 9,
        price: PRICE_LEVEL_9,
        effects: &[Effect::Guard(0.35)],
        rules: &[Rule::On(on(When::Parried, Does::Quicken(0.25, 2.0)))],
        skill: None,
    },
    PerkDef {
        key: "duellist",
        name: "Duellist",
        description: "20% more damage with only one enemy near.",
        sigil: Sigil::Duellist,
        rules: &[Rule::More(By::Any, [If::Alone, If::Always], 0.2)],
        ..pick(0)
    },
    PerkDef {
        key: "brawler",
        name: "Brawler",
        description: "6% more damage for each enemy close to you, to 24%.",
        sigil: Sigil::Brawler,
        rules: &[Rule::Twist(Twist::Brawler)],
        ..pick(0)
    },
    PerkDef {
        key: "dirty-fighting",
        name: "Dirty Fighting",
        description: "The third blow of a chain staggers a bleeding enemy.",
        sigil: Sigil::DirtyFighting,
        rules: &[Rule::On(
            on(When::Landed, Does::Stagger)
                .by(By::Finisher)
                .given(If::Bleeding),
        )],
        ..pick(1)
    },
    PerkDef {
        key: "flourish",
        name: "Flourish",
        description: "A kill by the third blow of a chain makes Lunge ready, and gives back 15 stamina.",
        sigil: Sigil::Flourish,
        rules: &[
            Rule::On(on(When::Slew, Does::Ready(Skill::Lunge, 0.0)).by(By::Finisher)),
            Rule::On(on(When::Slew, Does::Stamina(15.0)).by(By::Finisher)),
        ],
        ..pick(1)
    },
    PerkDef {
        key: "quick-reply",
        name: "Quick Reply",
        description: "A blow dodged makes Lunge ready, and your next blow 30% harder. Once every 5 seconds.",
        sigil: Sigil::QuickReply,
        rules: &[
            Rule::On(on(When::Slipped, Does::Ready(Skill::Lunge, 0.0)).every(5.0)),
            Rule::On(on(When::Slipped, Does::Edge(0.3)).every(5.0)),
        ],
        ..pick(2)
    },
    PerkDef {
        key: "blade-dance",
        name: "Blade Dance",
        description: "En Garde answers everyone who strikes in its second, not only the first.",
        sigil: Sigil::BladeDance,
        rules: &[Rule::Twist(Twist::BladeDance)],
        ..pick(2)
    },
    PerkDef {
        key: "showstopper",
        name: "Showstopper",
        description: "A kill by the third blow of a chain staggers everyone within 3 tiles.",
        sigil: Sigil::Showstopper,
        rules: &[Rule::On(
            on(When::Slew, Does::Cow(3.0)).by(By::Finisher).every(0.2),
        )],
        ..pick(3)
    },
    PerkDef {
        key: "thousand-cuts",
        name: "Thousand Cuts",
        description: "Every hit on a bleeding enemy opens the wound further.",
        sigil: Sigil::ThousandCuts,
        rules: &[Rule::On(
            on(When::Landed, Does::Bleed(2))
                .by(By::Swing)
                .given(If::Bleeding),
        )],
        ..pick(3)
    },
];

/// The Rogue: conniving and tricky. Soft feet, a sure knife, and a stronger brew
/// to dip it in. Between them, a step to an enemy's back and a stab that
/// takes all its poison at once.
const ROGUE: &[PerkDef] = &[
    PerkDef {
        key: "soft-soles",
        name: "Soft Soles",
        description: "Walks and runs 7% faster. Killing one who had not noticed you rouses no one.",
        sigil: Sigil::SoftSoles,
        level: 2,
        price: PRICE_LEVEL_2,
        effects: &[Effect::Movement(0.07)],
        rules: &[Rule::Twist(Twist::SoftSoles)],
        skill: None,
    },
    teaches(
        "shadowstep",
        Skill::Shadowstep,
        SKILL_LEVELS[0],
        SKILL_PRICES[0],
    ),
    PerkDef {
        key: "knife-work",
        name: "Knife Work",
        description: "10% more damage with melee weapons and bare hands. 60% more from behind.",
        sigil: Sigil::KnifeWork,
        level: 4,
        price: PRICE_LEVEL_4,
        effects: &[Effect::MeleeDamage(0.1)],
        rules: &[Rule::More(By::Swing, [If::Behind, If::Always], 0.6)],
        skill: None,
    },
    PerkDef {
        key: "catch-breath",
        name: "Catch Breath",
        description: "Stamina comes back 30% faster. An enemy dead of poison gives you 20 stamina.",
        sigil: Sigil::CatchBreath,
        level: 6,
        price: PRICE_LEVEL_6,
        effects: &[Effect::StaminaRegen(0.3)],
        rules: &[Rule::On(on(When::Withered, Does::Stamina(20.0)))],
        skill: None,
    },
    teaches(
        "coup-de-grace",
        Skill::CoupDeGrace,
        SKILL_LEVELS[1],
        SKILL_PRICES[1],
    ),
    PerkDef {
        key: "strong-brew",
        name: "Strong Brew",
        description: "25% more spell power: a stronger poison. An enemy with all the poison it can hold is chilled.",
        sigil: Sigil::StrongBrew,
        level: 9,
        price: PRICE_LEVEL_9,
        effects: &[Effect::SpellPower(0.25)],
        // For as long as that much poison lasts.
        rules: &[Rule::On(
            on(When::Landed, Does::Chill(Lasting::Poison.def().longest)).given(If::Steeped),
        )],
        skill: None,
    },
    PerkDef {
        key: "festering",
        name: "Festering",
        description: "Poison bites the staggered three times as hard.",
        sigil: Sigil::Festering,
        rules: &[Rule::Twist(Twist::Festering)],
        ..pick(0)
    },
    PerkDef {
        key: "twist-the-knife",
        name: "Twist the Knife",
        description: "15% more damage to the poisoned.",
        sigil: Sigil::TwistTheKnife,
        rules: &[Rule::More(By::Any, [If::Poisoned, If::Always], 0.15)],
        ..pick(0)
    },
    PerkDef {
        key: "vanish",
        name: "Vanish",
        description: "Falling below three tenths of your health, all but bosses lose you for 2 seconds. Once every 45 seconds.",
        sigil: Sigil::Vanish,
        rules: &[Rule::On(on(When::Low, Does::Vanish(2.0)).every(45.0))],
        ..pick(1)
    },
    PerkDef {
        key: "opportunist",
        name: "Opportunist",
        description: "After a blow dodged, your next blow counts as one on the unaware, and is 25% harder.",
        sigil: Sigil::Opportunist,
        rules: &[
            Rule::On(on(When::Slipped, Does::Opening)),
            Rule::On(on(When::Slipped, Does::Edge(0.25))),
        ],
        ..pick(1)
    },
    PerkDef {
        key: "chain-of-shadows",
        name: "Chain of Shadows",
        description: "Killing one who had not noticed you makes Shadowstep ready.",
        sigil: Sigil::ChainOfShadows,
        rules: &[Rule::On(
            on(When::Slew, Does::Ready(Skill::Shadowstep, 0.0)).given(If::Unaware),
        )],
        ..pick(2)
    },
    PerkDef {
        key: "plague-bearer",
        name: "Plague Bearer",
        description: "Coup de Grace leaves two doses of poison in everyone within 2 tiles.",
        sigil: Sigil::PlagueBearer,
        rules: &[Rule::On(
            on(When::Landed, Does::Spread(2.0, 2)).by(By::Skill(Skill::CoupDeGrace)),
        )],
        ..pick(2)
    },
    PerkDef {
        key: "assassin",
        name: "Assassin",
        description: "A blow on the unaware below half health kills, but for bosses.",
        sigil: Sigil::Assassin,
        rules: &[Rule::Slay(By::Any, [If::Unaware, If::Weak(0.5)])],
        ..pick(3)
    },
    PerkDef {
        key: "long-goodbye",
        name: "Long Goodbye",
        description: "Poison builds to eight doses.",
        sigil: Sigil::LongGoodbye,
        rules: &[Rule::Twist(Twist::LongGoodbye)],
        ..pick(3)
    },
];

/// Everything a character of `class` can learn, in the order it is shown.
/// A class's list may be any length: a new perk is one more row.
pub fn catalogue(class: Class) -> &'static [PerkDef] {
    match class {
        Class::Barbarian => BARBARIAN,
        Class::Ranger => RANGER,
        Class::Mage => MAGE,
        Class::Monk => MONK,
        Class::Apprentice => APPRENTICE,
        Class::Necromancer => NECROMANCER,
        Class::Swashbuckler => SWASHBUCKLER,
        Class::Rogue => ROGUE,
    }
}

/// The entry of `class`'s [`catalogue`] a save calls `key`, and where it
/// stands in the list.
pub fn by_key(class: Class, key: &str) -> Option<(usize, &'static PerkDef)> {
    catalogue(class)
        .iter()
        .enumerate()
        .find(|(_, d)| d.key == key)
}

/// The [`catalogue`] entry the character's `index`th perk is, if it stands
/// where its class's catalogue puts it, by name.
pub fn def_of(ch: &Character, index: usize) -> Option<&'static PerkDef> {
    let def = catalogue(ch.class).get(index)?;
    (ch.perks.get(index)?.name == def.name).then_some(def)
}

/// The other perk of the pick that the `index`th entry of `class`'s
/// [`catalogue`] is one of, if it is: the one at the same level.
pub fn rival(class: Class, index: usize) -> Option<usize> {
    let defs = catalogue(class);
    let level = defs.get(index)?.level;
    (0..defs.len()).find(|&i| i != index && defs[i].level == level)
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
        .enumerate()
        .map(|(i, def)| Perk {
            name: def.name.to_string(),
            state: if trained[i] {
                PerkState::Trained
            } else if rival(ch.class, i).is_some_and(|r| trained[r]) {
                PerkState::Closed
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
    /// The other of the pick was learned.
    Closed,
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
            TrainError::Closed => "You chose the other".to_string(),
            TrainError::CannotAfford => "Not enough coin".to_string(),
            TrainError::Nothing => "Nothing there".to_string(),
        }
    }
}

/// What the trainer asks `ch` for what `def` teaches: its price, as their
/// race has it.
pub fn price(ch: &Character, def: &PerkDef) -> u64 {
    def.price * ch.race.def().training_price / 100
}

/// Pays the trainer for the `index`th entry of the character's class's
/// [`catalogue`] and learns it, for good. Nothing changes if it fails,
/// except that the character's list is brought in line ([`refresh`]).
/// What it changes in the fight reaches it when the world next brings the
/// fighter in line with the character.
pub fn train(ch: &mut Character, index: usize) -> Result<(), TrainError> {
    refresh(ch);
    let def = catalogue(ch.class).get(index).ok_or(TrainError::Nothing)?;
    match ch.perks[index].state {
        PerkState::Trained => return Err(TrainError::Trained),
        PerkState::Locked(level) => return Err(TrainError::Locked(level)),
        PerkState::Closed => return Err(TrainError::Closed),
        PerkState::Trainable => {}
    }
    let price = price(ch, def);
    if ch.currency < price {
        return Err(TrainError::CannotAfford);
    }
    ch.currency = ch.currency.saturating_sub(price);
    ch.perks[index].state = PerkState::Trained;
    // The other of a pick is closed by it.
    refresh(ch);
    Ok(())
}

/// What a character's trained perks do in play, all together: multipliers
/// on what the fight already has (1 for none) and stamina added (0 for
/// none). Perks work on top of what attributes give (see
/// [`crate::derived`]).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Boons {
    /// Maximum health has this added, before it is multiplied.
    pub health: f32,
    /// Maximum health is multiplied by this.
    pub max_health: f32,
    /// Maximum mana is multiplied by this.
    pub max_mana: f32,
    /// Maximum stamina has this added.
    pub max_stamina: f32,
    /// The damage of melee weapons and bare hands is multiplied by this.
    pub melee_damage: f32,
    /// The damage of bows is multiplied by this.
    pub ranged_damage: f32,
    /// The damage of staves and wands is multiplied by this.
    pub spell_power: f32,
    /// The windup and recovery of melee weapons are divided by this.
    pub melee_speed: f32,
    /// The windup and recovery of bows are divided by this.
    pub ranged_speed: f32,
    /// The windup and recovery of staves and wands are divided by this.
    pub cast_speed: f32,
    /// Walking and running speed are multiplied by this.
    pub movement: f32,
    /// Stamina comes back this many times as fast.
    pub stamina_regen: f32,
    /// Mana comes back this many times as fast.
    pub mana_regen: f32,
    /// The share of a blocked blow that gets through is multiplied by this.
    pub guard: f32,
    /// Seconds added to how long the raised last.
    pub raised_life: f32,
    /// How long a skill is waited for is multiplied by this.
    pub cooldown: f32,
    /// The blows of the raised and of a deckhand are multiplied by this.
    pub companions: f32,
    /// The strength of a dose of poison or bleeding is multiplied by this.
    pub poison: f32,
    /// The impact of a blow is multiplied by this.
    pub impact: f32,
    /// Points added to the damage of bare hands.
    pub bare_hands: f32,
    /// How far off enemies notice from is multiplied by this.
    pub noticed: f32,
    /// What a health or a mana potion restores is multiplied by this.
    pub potions: f32,
    /// Coin found is multiplied by this.
    pub coin: f32,
    /// Experience earned is multiplied by this.
    pub learning: f32,
    /// Health given back is multiplied by this, whatever gives it.
    pub healing: f32,
    /// The damage that gets past the guard and the armour is multiplied by
    /// this.
    pub harm: f32,
    /// Luck with what is found is multiplied by this.
    pub luck: f32,
}

impl Boons {
    /// No perks: changes nothing.
    pub const NONE: Boons = Boons {
        health: 0.0,
        max_health: 1.0,
        max_mana: 1.0,
        max_stamina: 0.0,
        melee_damage: 1.0,
        ranged_damage: 1.0,
        spell_power: 1.0,
        melee_speed: 1.0,
        ranged_speed: 1.0,
        cast_speed: 1.0,
        movement: 1.0,
        stamina_regen: 1.0,
        mana_regen: 1.0,
        guard: 1.0,
        raised_life: 0.0,
        cooldown: 1.0,
        companions: 1.0,
        poison: 1.0,
        impact: 1.0,
        bare_hands: 0.0,
        noticed: 1.0,
        potions: 1.0,
        coin: 1.0,
        learning: 1.0,
        healing: 1.0,
        harm: 1.0,
        luck: 1.0,
    };

    /// These boons with `effect` added: shares multiply, so two perks on
    /// the same number compound.
    pub fn with(mut self, effect: Effect) -> Boons {
        match effect {
            Effect::MaxHealth(s) => self.max_health *= 1.0 + s,
            Effect::Health(n) => self.health += n,
            Effect::MaxMana(s) => self.max_mana *= 1.0 + s,
            Effect::MaxStamina(n) => self.max_stamina += n,
            Effect::MeleeDamage(s) => self.melee_damage *= 1.0 + s,
            Effect::RangedDamage(s) => self.ranged_damage *= 1.0 + s,
            Effect::SpellPower(s) => self.spell_power *= 1.0 + s,
            Effect::AttackSpeed(s) => {
                self.melee_speed *= 1.0 + s;
                self.ranged_speed *= 1.0 + s;
            }
            Effect::RangedSpeed(s) => self.ranged_speed *= 1.0 + s,
            Effect::CastSpeed(s) => self.cast_speed *= 1.0 + s,
            Effect::Movement(s) => self.movement *= 1.0 + s,
            Effect::StaminaRegen(s) => self.stamina_regen *= 1.0 + s,
            Effect::ManaRegen(s) => self.mana_regen *= 1.0 + s,
            Effect::Guard(s) => self.guard *= (1.0 - s).max(0.0),
            Effect::RaisedLife(n) => self.raised_life += n,
            Effect::Cooldown(s) => self.cooldown *= (1.0 - s).max(0.0),
            Effect::Companions(s) => self.companions *= 1.0 + s,
            Effect::Poison(s) => self.poison *= 1.0 + s,
            Effect::Impact(s) => self.impact *= 1.0 + s,
            Effect::BareHands(n) => self.bare_hands += n,
            Effect::Quiet(s) => self.noticed *= (1.0 - s).max(0.0),
            Effect::Potions(s) => self.potions *= 1.0 + s,
            Effect::Coin(s) => self.coin *= 1.0 + s,
            Effect::Learning(s) => self.learning *= 1.0 + s,
            Effect::Healing(s) => self.healing *= 1.0 + s,
            Effect::Harm(s) => self.harm *= 1.0 + s,
            Effect::Luck(s) => self.luck *= 1.0 + s,
        }
        self
    }

    /// The multiplier on the damage of a weapon that attacks by `attack`.
    pub fn damage_for(&self, attack: Attack) -> f32 {
        match attack {
            Attack::Melee => self.melee_damage,
            Attack::Ranged => self.ranged_damage,
            Attack::Magic => self.spell_power,
        }
    }

    /// The divisor on the windup and recovery of a weapon that attacks by
    /// `attack`.
    pub fn speed_for(&self, attack: Attack) -> f32 {
        match attack {
            Attack::Melee => self.melee_speed,
            Attack::Ranged => self.ranged_speed,
            Attack::Magic => self.cast_speed,
        }
    }

    /// `weapon` as these boons wield it: its damage scaled, its windup and
    /// recovery shortened. Nothing else about it changes.
    pub fn weapon(&self, weapon: Weapon) -> Weapon {
        let speed = self.speed_for(weapon.attack);
        Weapon {
            damage: weapon.damage * self.damage_for(weapon.attack),
            windup: weapon.windup / speed,
            recover: weapon.recover / speed,
            ..weapon
        }
    }
}

impl Default for Boons {
    fn default() -> Self {
        Boons::NONE
    }
}

/// What `ch`'s trained perks do in play. A perk counts only when it is
/// trained and stands where its class's [`catalogue`] puts it, by name.
pub fn boons(ch: &Character) -> Boons {
    (0..ch.perks.len())
        .filter(|&i| ch.perks[i].state == PerkState::Trained)
        .filter_map(|i| def_of(ch, i))
        .flat_map(|def| def.effects.iter().copied())
        .fold(Boons::NONE, Boons::with)
}

/// What `ch`'s trained perks do in the fight besides, each rule with the
/// sigil of the perk it is of. Counted as [`boons`] counts them.
pub fn rules(ch: &Character) -> impl Iterator<Item = (Sigil, Rule)> {
    let race = ch.race.def();
    (0..ch.perks.len())
        .filter(|&i| ch.perks[i].state == PerkState::Trained)
        .filter_map(|i| def_of(ch, i))
        .flat_map(|def| def.rules.iter().map(|&rule| (def.sigil, rule)))
        // Last, so that a perk answers a killing blow before a race does,
        // and a race, which will again, before a relic.
        .chain(race.rules.iter().map(|&rule| (race.sigil, rule)))
        .chain(
            Relic::worn(&ch.inventory)
                .into_iter()
                .flat_map(|relic| relic.rules().map(|rule| (Sigil::Relic, rule))),
        )
}

/// The rules of the perk a save calls `key`, whoever's it is, as
/// [`crate::combat::Fighter::take_rules`] takes them.
#[cfg(test)]
pub fn rules_of(key: &str) -> impl Iterator<Item = (Sigil, Rule)> {
    let mut all = Class::ALL.into_iter().filter_map(|c| by_key(c, key));
    let (_, def) = all.next().unwrap_or_else(|| panic!("no perk {key:?}"));
    def.rules.iter().map(|&rule| (def.sigil, rule))
}

/// `ch` with everything learned that their level allows, for nothing: of
/// each pick the first of the two, or with `side` 1 the second.
#[cfg(test)]
pub fn learn_all(ch: &mut Character, side: usize) {
    refresh(ch);
    for i in 0..ch.perks.len() {
        let other = rival(ch.class, i).is_some_and(|r| (r < i) == (side == 0));
        if ch.perks[i].state == PerkState::Trainable && !other {
            ch.perks[i].state = PerkState::Trained;
        }
    }
    refresh(ch);
}

/// The active skills `ch` has trained, each in its own slot
/// ([`crate::skills::SkillDef::slot`]). Counted as a perk is: trained, and
/// standing where the class's [`catalogue`] puts it.
pub fn skills(ch: &Character) -> [Option<Skill>; SLOTS] {
    let mut known = [None; SLOTS];
    for i in 0..ch.perks.len() {
        if ch.perks[i].state != PerkState::Trained {
            continue;
        }
        if let Some(skill) = def_of(ch, i).and_then(|def| def.skill)
            && let Some(slot) = known.get_mut(skill.def().slot)
        {
            *slot = Some(skill);
        }
    }
    known
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::combat::{FISTS, SWORD};
    use crate::items::WeaponKind;

    /// The level that makes all of `class`'s perks trainable, and never
    /// less than 10.
    pub(super) fn top_level(class: Class) -> u32 {
        catalogue(class).iter().map(|d| d.level).fold(10, u32::max)
    }

    fn at_level(class: Class, level: u32, coin: u64) -> Character {
        let mut ch = Character::new("Test", class);
        ch.level = level;
        ch.currency = coin;
        refresh(&mut ch);
        ch
    }

    #[test]
    fn every_catalogue_rises_and_every_perk_is_whole() {
        let mut names = std::collections::HashSet::new();
        let mut keys = std::collections::HashSet::new();
        let mut sigils = std::collections::HashSet::new();
        for class in Class::ALL {
            let defs = catalogue(class);
            // Something to learn from level 2, and each later one needs a
            // higher level and more coin than the one before.
            assert_eq!(defs.first().map(|d| d.level), Some(2), "{class:?}");
            for (i, w) in defs.windows(2).enumerate() {
                // Or, past the last of those everyone learns, it is the
                // other of a pick, and asks the same.
                if rival(class, i) == Some(i + 1) {
                    assert!(PICK_LEVELS.contains(&w[0].level));
                    assert_eq!(w[0].price, w[1].price);
                } else {
                    assert!(w[0].level < w[1].level && w[0].price < w[1].price);
                }
            }
            for level in PICK_LEVELS {
                let of = defs.iter().filter(|d| d.level == level);
                assert_eq!(of.count(), 2, "{class:?} at {level}");
            }
            for (i, def) in defs.iter().enumerate() {
                assert!(names.insert(def.name), "{} twice", def.name);
                assert!(!def.description.is_empty() && def.description.is_ascii());
                // A perk does something in the fight, and one of those
                // everyone learns changes a number as well; a skill's row
                // is the skill's own and does neither.
                match def.skill {
                    None => {
                        assert!(!def.rules.is_empty(), "{} does nothing", def.name);
                        let picked = rival(class, i).is_some();
                        assert_eq!(def.effects.is_empty(), picked, "{}", def.name);
                    }
                    Some(skill) => {
                        let own = skill.def();
                        assert!(def.effects.is_empty() && def.rules.is_empty());
                        assert_eq!(
                            (def.name, def.description, def.sigil),
                            (own.name, own.description, own.sigil)
                        );
                        assert_eq!(def.level, SKILL_LEVELS[own.slot]);
                        assert_eq!(def.price, SKILL_PRICES[own.slot]);
                    }
                }
                assert!(sigils.insert(def.sigil), "{} shares a sigil", def.name);
                // A key is one lower-case word a save can hold, never a
                // number (old saves name perks by number), and no other
                // perk's.
                let key = def.key;
                assert!(key.starts_with(|c: char| c.is_ascii_lowercase()), "{key:?}");
                assert!(
                    key.bytes()
                        .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-'),
                    "{key:?}"
                );
                assert!(keys.insert(key), "{key:?} twice");
                assert_eq!(by_key(class, key), Some((i, def)));
            }
            assert_eq!(by_key(class, "something-else"), None);
        }
    }

    #[test]
    fn the_list_follows_the_level_and_keeps_what_was_trained() {
        for class in Class::ALL {
            let defs = catalogue(class);
            let mut ch = Character::new("Test", class);
            // A new character has nothing to show, and level 1 nothing to
            // train.
            assert!(ch.perks.is_empty());
            refresh(&mut ch);
            assert_eq!(ch.perks.len(), defs.len());
            for (perk, def) in ch.perks.iter().zip(defs) {
                assert_eq!(perk.name, def.name);
                assert_eq!(perk.state, PerkState::Locked(def.level));
            }
            // Gaining a level fills it in by itself.
            let mut fresh = Character::new("Test", class);
            assert_eq!(fresh.gain_xp(100), 1);
            assert_eq!(fresh.perks[0].state, PerkState::Trainable);
            assert_eq!(fresh.perks[1].state, PerkState::Locked(defs[1].level));
            // What was trained stays trained, whatever the level says.
            let mut ch = at_level(class, defs[1].level, defs[1].price);
            train(&mut ch, 1).unwrap();
            ch.level = 1;
            refresh(&mut ch);
            assert_eq!(ch.perks[1].state, PerkState::Trained);
            assert_eq!(ch.perks[0].state, PerkState::Locked(defs[0].level));
            // Refreshing twice is refreshing once.
            let once = ch.clone();
            refresh(&mut ch);
            assert_eq!(ch, once);
        }
    }

    #[test]
    fn training_takes_the_price_and_lasts() {
        for class in Class::ALL {
            let defs = catalogue(class);
            let coin = defs.iter().map(|d| d.price).sum();
            let mut ch = at_level(class, top_level(class), coin);
            for (i, def) in defs.iter().enumerate() {
                let before = ch.currency;
                // Of a pick, the second is closed by the first.
                if let Some(first) = rival(class, i).filter(|&r| r < i) {
                    assert_eq!(ch.perks[i].state, PerkState::Closed);
                    assert_eq!(train(&mut ch, i), Err(TrainError::Closed));
                    assert_eq!(ch.currency, before);
                    assert_eq!(ch.perks[first].state, PerkState::Trained);
                    continue;
                }
                assert_eq!(train(&mut ch, i), Ok(()));
                assert_eq!(ch.currency, before - price(&ch, def));
                assert_eq!(ch.perks[i].state, PerkState::Trained);
            }
            // Exactly the price is enough.
            let mut exact = at_level(class, 2, 0);
            exact.currency = price(&exact, &defs[0]);
            assert_eq!(train(&mut exact, 0), Ok(()));
            assert_eq!(exact.currency, 0);
        }
    }

    #[test]
    fn a_refusal_changes_nothing() {
        for class in Class::ALL {
            let defs = catalogue(class);
            let check = |ch: &Character, index: usize, want: TrainError| {
                let mut c = ch.clone();
                assert_eq!(train(&mut c, index), Err(want));
                assert_eq!(&c, ch);
                assert!(!want.message().is_empty());
            };
            // At the second perk's level, the third is out of reach.
            let ch = at_level(class, defs[1].level, 100_000);
            check(&ch, 2, TrainError::Locked(defs[2].level));
            check(&ch, defs.len(), TrainError::Nothing);
            check(&ch, usize::MAX, TrainError::Nothing);
            let mut poor = at_level(class, defs[1].level, 0);
            poor.currency = price(&poor, &defs[1]) - 1;
            check(&poor, 1, TrainError::CannotAfford);
            let mut done = ch.clone();
            train(&mut done, 0).unwrap();
            check(&done, 0, TrainError::Trained);
        }
        assert_eq!(TrainError::Locked(6).message(), "Come back at level 6");
    }

    #[test]
    fn nothing_trained_changes_nothing() {
        for class in Class::ALL {
            assert_eq!(boons(&Character::new("Test", class)), Boons::NONE);
            assert_eq!(boons(&at_level(class, top_level(class), 0)), Boons::NONE);
        }
        for w in [SWORD, FISTS, Weapon::of(WeaponKind::Bow, 7.0)] {
            assert_eq!(Boons::NONE.weapon(w), w);
        }
        assert_eq!(Boons::default(), Boons::NONE);
    }

    #[test]
    fn a_perk_counts_only_under_its_own_name() {
        let mut ch = at_level(Class::Barbarian, top_level(Class::Barbarian), 0);
        ch.perks[0] = Perk {
            name: "Something Else".to_string(),
            state: PerkState::Trained,
        };
        assert_eq!(boons(&ch), Boons::NONE);
    }

    #[test]
    fn a_weapon_perk_touches_only_its_own_kind_of_weapon() {
        let bow = Weapon::of(WeaponKind::Bow, 10.0);
        let staff = Weapon::of(WeaponKind::Staff, 10.0);
        let axe = Weapon::of(WeaponKind::Axe, 10.0);
        let close = |a: f32, b: f32| (a - b).abs() < 1e-4;
        for (effect, hits) in [
            (Effect::MeleeDamage(0.12), axe),
            (Effect::RangedDamage(0.12), bow),
            (Effect::SpellPower(0.15), staff),
            (Effect::RangedSpeed(0.12), bow),
            (Effect::CastSpeed(0.12), staff),
        ] {
            let b = Boons::NONE.with(effect);
            for w in [axe, bow, staff, FISTS] {
                let got = b.weapon(w);
                if w == hits || (w == FISTS && matches!(effect, Effect::MeleeDamage(_))) {
                    assert_ne!(got, w, "{effect:?} left {w:?} alone");
                } else {
                    assert_eq!(got, w, "{effect:?} moved {w:?}");
                }
                // Damage or speed, never both.
                let damage = matches!(
                    effect,
                    Effect::MeleeDamage(_) | Effect::RangedDamage(_) | Effect::SpellPower(_)
                );
                if damage {
                    assert_eq!((got.windup, got.recover), (w.windup, w.recover));
                } else {
                    assert!(close(got.damage, w.damage));
                }
            }
        }
        // Two perks on one number compound.
        let twice = Boons::NONE
            .with(Effect::Movement(0.1))
            .with(Effect::Movement(0.1));
        assert!(close(twice.movement, 1.21));
        assert_eq!(Boons::NONE.with(Effect::Guard(2.0)).guard, 0.0);
    }
}

/// Each perk at work in the world: it changes exactly what it says, and
/// nothing else.
#[cfg(test)]
mod in_the_world {
    use super::*;
    use crate::{
        combat::{self, MANA_REGEN, STAMINA_DELAY, STAMINA_REGEN, Stance},
        items::AttackKind,
        player::WALK_SPEED,
        run::Run,
        world::World,
    };
    use engine::{InputState, KeyCode, glam::Vec2};

    const DT: f32 = 1.0 / 60.0;

    /// A world with no enemies, playing `class` at level 10 (or whatever
    /// level its last perk needs) with coin to train anything.
    fn calm(class: Class) -> World {
        let mut world = World::with_class(Run::new(1), class);
        world.combat.enemies.clear();
        world.character.level = super::tests::top_level(class);
        world.character.currency = 100_000;
        refresh(&mut world.character);
        // An Apprentice's own weapon goes by the level.
        world.apply_gear();
        world
    }

    fn learn_at(world: &mut World, index: usize) {
        train(&mut world.character, index).unwrap();
        world.apply_gear();
    }

    /// Trains the perk a save calls `key`, wherever it stands in the list.
    fn learn(world: &mut World, key: &str) {
        let (index, _) = by_key(world.character.class, key).expect(key);
        learn_at(world, index);
    }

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

    /// Every number a perk might change, as the world has it.
    #[derive(Debug, Clone, Copy, PartialEq)]
    struct Numbers([f32; 12]);

    const NAMES: [&str; 12] = [
        "max health",
        "max mana",
        "max stamina",
        "damage",
        "windup",
        "recovery",
        "guard",
        "stamina regen",
        "mana regen",
        "movement",
        "the raised's time",
        "venom",
    ];

    fn numbers(world: &World) -> Numbers {
        let f = &world.combat.fighter;
        Numbers([
            f.max_health,
            f.max_mana,
            f.max_stamina,
            f.weapon.damage,
            f.weapon.windup,
            f.weapon.recover,
            f.block_share,
            f.stamina_regen,
            f.mana_regen,
            crate::derived::movement(&world.character),
            f.raises.map_or(0.0, |r| r.life),
            f.venom,
        ])
    }

    /// What `effect` should make of `before`, with a weapon of the `armed`
    /// kind in hand.
    fn expected(before: Numbers, effect: Effect, armed: AttackKind) -> Numbers {
        let mut n = before.0;
        match effect {
            Effect::MaxHealth(s) => n[0] = (n[0] * (1.0 + s)).round(),
            Effect::MaxMana(s) => n[1] = (n[1] * (1.0 + s)).round(),
            Effect::MaxStamina(add) => n[2] += add,
            Effect::MeleeDamage(s) if armed == AttackKind::Melee => n[3] *= 1.0 + s,
            Effect::RangedDamage(s) if armed == AttackKind::Ranged => n[3] *= 1.0 + s,
            Effect::SpellPower(s) if armed == AttackKind::Magic => n[3] *= 1.0 + s,
            Effect::SpellPower(s) => n[11] *= 1.0 + s,
            // For another kind of weapon than the one in hand.
            Effect::MeleeDamage(_) | Effect::RangedDamage(_) => {}
            Effect::AttackSpeed(s) | Effect::RangedSpeed(s) | Effect::CastSpeed(s) => {
                n[4] /= 1.0 + s;
                n[5] /= 1.0 + s;
            }
            Effect::Guard(s) => n[6] *= 1.0 - s,
            Effect::StaminaRegen(s) => n[7] *= 1.0 + s,
            Effect::ManaRegen(s) => n[8] *= 1.0 + s,
            Effect::Movement(s) => n[9] *= 1.0 + s,
            Effect::RaisedLife(add) => n[10] += add,
            Effect::Poison(s) => n[11] *= 1.0 + s,
            Effect::Health(_)
            | Effect::Cooldown(_)
            | Effect::Companions(_)
            | Effect::Impact(_)
            | Effect::BareHands(_)
            | Effect::Quiet(_)
            | Effect::Potions(_)
            | Effect::Coin(_)
            | Effect::Learning(_)
            | Effect::Healing(_)
            | Effect::Harm(_)
            | Effect::Luck(_) => {
                unreachable!("no perk gives it")
            }
        }
        Numbers(n)
    }

    #[test]
    fn each_perk_changes_exactly_what_it_says() {
        for class in Class::ALL {
            for (i, def) in catalogue(class).iter().enumerate() {
                let mut world = calm(class);
                let before = numbers(&world);
                learn_at(&mut world, i);
                let after = numbers(&world);
                let want = def
                    .effects
                    .iter()
                    .fold(before, |n, &e| expected(n, e, class.def().weapon.attack()));
                let mut moved = 0;
                for k in 0..NAMES.len() {
                    let (got, want, was) = (after.0[k], want.0[k], before.0[k]);
                    assert!(
                        (got - want).abs() <= 1e-4 * want.abs().max(1.0),
                        "{}: {} is {got}, not {want}",
                        def.name,
                        NAMES[k]
                    );
                    moved += usize::from(got != was);
                }
                // A perk moves a number; a skill moves none, and is there
                // on its key.
                // A Rogue's spell power is their poison's, not the blade's,
                // and nobody else has any.
                assert_eq!(moved >= 1, !def.effects.is_empty(), "{}", def.name);
                // Its rules are the fight's, under its own sigil.
                let told = world.combat.fighter.knack.rules.iter();
                let race = world.character.race.def().sigil;
                let told: Vec<_> = told.filter(|t| t.sigil != race).collect();
                assert!(told.iter().all(|t| t.sigil == def.sigil));
                assert!(told.iter().map(|t| t.rule).eq(def.rules.iter().copied()));
                if let Some(skill) = def.skill {
                    let slot = skill.def().slot;
                    assert_eq!(skills(&world.character)[slot], Some(skill));
                    assert_eq!(world.combat.fighter.skills[slot], Some(skill));
                }
                // The fight's weapon is the one the character sheet shows.
                assert_eq!(
                    world.combat.fighter.weapon,
                    crate::derived::weapon(&world.character)
                );
            }
        }
    }

    #[test]
    fn heavy_hands_shows_on_the_sheet() {
        let mut world = calm(Class::Barbarian);
        let (low, high) = crate::derived::damage_range(&world.character);
        learn(&mut world, "heavy-hands");
        let (l, h) = crate::derived::damage_range(&world.character);
        assert!(l >= low && h > high, "{low}-{high} to {l}-{h}");
    }

    #[test]
    fn thick_hide_and_deep_well_raise_the_pools() {
        let mut barbarian = calm(Class::Barbarian);
        let health = barbarian.character.max_health();
        learn(&mut barbarian, "thick-hide");
        assert_eq!(
            barbarian.character.max_health(),
            (health as f32 * 1.15).round() as u32
        );
        assert_eq!(
            barbarian.combat.fighter.max_health,
            barbarian.character.max_health() as f32
        );
        let mut mage = calm(Class::Mage);
        let mana = mage.character.max_mana();
        learn(&mut mage, "deep-well");
        assert_eq!(
            mage.character.max_mana(),
            (mana as f32 * 1.25).round() as u32
        );
        // Room to fill, not filled: drinking and resting do that.
        assert!(mage.combat.fighter.mana < mage.combat.fighter.max_mana);
    }

    #[test]
    fn second_wind_and_long_wind_bring_more_stamina_back() {
        let regained = |class: Class, perk: Option<&str>, seconds: f32| {
            let mut world = calm(class);
            if let Some(key) = perk {
                learn(&mut world, key);
            }
            world.combat.fighter.stamina = 0.0;
            world.combat.fighter.rested = STAMINA_DELAY;
            run_ticks(&mut world, &[], (seconds / DT).round() as u32);
            world.combat.fighter.stamina
        };
        // What the class's own Agility gives, the perks work on top of.
        let agility = |class: Class| crate::derived::Derived::of(&class.base_attributes());
        let rate = STAMINA_REGEN * agility(Class::Barbarian).stamina_regen;
        let plain = regained(Class::Barbarian, None, 1.0);
        let winded = regained(Class::Barbarian, Some("second-wind"), 1.0);
        assert!((plain - rate).abs() < 0.5, "{plain}");
        assert!((winded - rate * 1.35).abs() < 0.5, "{winded}");
        // Long Wind: more to fill, and it fills.
        let rested = combat::MAX_STAMINA * agility(Class::Ranger).max_stamina;
        let full = regained(Class::Ranger, Some("long-wind"), 10.0);
        assert_eq!(full, rested + 25.0);
        assert_eq!(regained(Class::Ranger, None, 10.0), rested);
    }

    #[test]
    fn wellspring_brings_mana_back_faster() {
        let regained = |perk: bool| {
            let mut world = calm(Class::Mage);
            if perk {
                learn(&mut world, "wellspring");
            }
            world.combat.fighter.mana = 0.0;
            run_ticks(&mut world, &[], 120);
            world.combat.fighter.mana
        };
        let (plain, quick) = (regained(false), regained(true));
        assert!((plain - 2.0 * MANA_REGEN).abs() < 0.1, "{plain}");
        assert!((quick - 3.0 * MANA_REGEN).abs() < 0.1, "{quick}");
    }

    #[test]
    fn fleet_foot_walks_further() {
        let walked = |perk: bool| {
            let mut world = calm(Class::Ranger);
            if perk {
                learn(&mut world, "fleet-foot");
            }
            let start = world.player.pos;
            run_ticks(&mut world, &[KeyCode::KeyW], 30);
            (
                world.player.pos.distance(start),
                crate::derived::movement(&world.character),
            )
        };
        let (plain, pace) = walked(false);
        let (fleet, quick) = walked(true);
        assert!((quick / pace - 1.08).abs() < 1e-5);
        for (went, pace) in [(plain, pace), (fleet, quick)] {
            let expected = WALK_SPEED * pace * DT * 30.0;
            assert!((went - expected).abs() < 1e-3, "{went} for {expected}");
        }
    }

    #[test]
    fn bulwark_holds_back_more_of_a_blocked_blow() {
        let taken = |perk: bool| {
            let mut world = calm(Class::Barbarian);
            if perk {
                learn(&mut world, "bulwark");
            }
            let f = &mut world.combat.fighter;
            f.stance = Stance::Guarding { t: 1.0 };
            let before = f.health;
            let ahead = Vec2::new(0.0, -1.0);
            // What the armour the run starts in lets by reaches the guard.
            let past_armour = f.armoured(20.0);
            assert!(past_armour < 20.0);
            let outcome = f.receive(20.0, ahead, ahead, &mut Vec::new());
            assert_eq!(outcome, combat::Outcome::Blocked);
            (before - f.health, past_armour)
        };
        let ((plain, past_armour), (held, _)) = (taken(false), taken(true));
        assert!(
            (plain - past_armour * combat::WEAPON_BLOCK).abs() < 1e-4,
            "{plain}"
        );
        assert!((held - plain * 0.6).abs() < 1e-4, "{held}");
    }
}
