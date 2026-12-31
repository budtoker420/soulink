//! What the player's Discord profile says they are doing: where they are in
//! the game and who they are playing, told to Discord through
//! [`engine::discord`] whenever it changes.
//!
//! Nothing that could tell anyone who the player is goes in: no character
//! or save names, no seed, no paths. Only where they are, and the level,
//! trait, race and class.

use engine::discord::{Activity, Presence};

use crate::{
    items::Class,
    menu::Menu,
    races::Race,
    run::FLOORS_PER_LAYER,
    town::{self, Role},
    traits::Trait,
    world::{Phase, World},
};

/// The Discord application id built into the game: what the profile shows
/// the game as, but for a player who puts an id of their own
/// (`discord_app_id`) in their settings file.
pub const APP_ID: u64 = 1_584_693_609_557_528_658;

/// Where the classes' pictures are, each named by its class's key. Discord
/// fetches them, not the game. Every game already out looks here, so the
/// files must stay where they are and keep their names.
const PICTURES: &str = "https://raw.githubusercontent.com/budtoker420/soulink/main/assets/rpc";

/// A checksum of the pictures, put on the end of their addresses. Discord
/// keeps a picture by its address, so one redrawn under the same name would
/// go on showing as it was.
const PICTURES_SUM: &str = "a7fd16ce";

/// Who is being played, as the profile says it: "Lv. 12 Captain Skeleton
/// Swashbuckler".
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Who {
    pub level: u32,
    /// The run's trait, if one was picked.
    pub run_trait: Option<Trait>,
    pub race: Race,
    pub class: Class,
}

/// What a floor of the dungeon holds besides ordinary enemies.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Normal,
    SubBoss,
    Boss,
}

/// A place in the game a character can be.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Where {
    /// [Town], between the layers.
    Town,
    /// A floor of the dungeon: its layer, its place in the layer (1 to
    /// [`FLOORS_PER_LAYER`]) and what it holds.
    Floor { layer: u32, floor: u32, kind: Kind },
}

/// What the player is doing, as far as their profile is concerned. Cheap to
/// make every tick and to compare: the words are only made from it when it
/// changes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Doing {
    /// At a screen before a run. The world behind it is scenery, so nobody
    /// is being played.
    Choosing(Menu),
    /// Playing, in [Town] or on a floor, and dealing with one of the
    /// townsfolk if their screen is up.
    Playing {
        at: Where,
        dealing: Option<Role>,
        who: Who,
    },
    /// At an altar, its bargain before them.
    Bargaining { who: Who },
    /// Fallen, at `at`: the death screen is up.
    Dead { at: Where, who: Who },
}

impl Doing {
    /// What `world`'s player is doing. A screen before a run wins over the
    /// scenery behind it.
    pub fn of(world: &World) -> Self {
        if let Some(menu) = world.session.menu {
            return Self::Choosing(menu);
        }
        let who = Who {
            level: world.character.level,
            run_trait: world.character.run_trait,
            race: world.character.race,
            class: world.character.class,
        };
        let at = if world.town.is_some() {
            Where::Town
        } else {
            Where::Floor {
                layer: world.run.layer(),
                floor: world.run.floor_in_layer(),
                kind: match world.floor.kind {
                    dungeon::FloorKind::SubBoss => Kind::SubBoss,
                    dungeon::FloorKind::Boss => Kind::Boss,
                    dungeon::FloorKind::Normal | dungeon::FloorKind::Town => Kind::Normal,
                },
            }
        };
        if matches!(world.phase, Phase::Dead { .. }) {
            return Self::Dead { at, who };
        }
        if world.bargain.is_some() {
            return Self::Bargaining { who };
        }
        let dealing = match at {
            Where::Town => world.dealing,
            Where::Floor { .. } => None,
        };
        Self::Playing { at, dealing, who }
    }

    /// The first line: where the player is and what they are at.
    pub fn details(self) -> String {
        match self {
            Self::Choosing(Menu::Characters) => "Choosing a character".to_string(),
            Self::Choosing(Menu::Leaderboard) => "Looking over past runs".to_string(),
            Self::Choosing(Menu::Races | Menu::Classes) => "Choosing a class".to_string(),
            Self::Playing {
                dealing: Some(Role::Merchant),
                ..
            } => "Trading with the merchant".to_string(),
            Self::Playing {
                dealing: Some(Role::Trainer),
                ..
            } => "Learning from the trainer".to_string(),
            Self::Playing {
                dealing: Some(Role::Jeweller),
                ..
            } => "Trading with the jeweller".to_string(),
            Self::Playing {
                dealing: Some(Role::Smuggler),
                ..
            } => "Trading in the dark".to_string(),
            Self::Playing {
                at: Where::Town, ..
            } => format!("In {}", town::NAME),
            Self::Playing {
                at: Where::Floor { layer, floor, kind },
                ..
            } => floor_words(layer, floor, kind),
            Self::Bargaining { .. } => "Weighing an altar's bargain".to_string(),
            Self::Dead {
                at: Where::Town, ..
            } => format!("Died in {}", town::NAME),
            Self::Dead {
                at: Where::Floor { layer, floor, kind },
                ..
            } => format!("Died on {}", floor_words(layer, floor, kind)),
        }
    }

    /// The second line: who is being played, or empty when nobody is.
    pub fn state(self) -> String {
        match self {
            Self::Choosing(_) => String::new(),
            Self::Playing { who, .. } | Self::Bargaining { who } | Self::Dead { who, .. } => {
                let the_trait = who
                    .run_trait
                    .map_or(String::new(), |t| format!("{} ", t.name()));
                format!(
                    "Lv. {} {the_trait}{}",
                    who.level,
                    who.race.and_class(who.class)
                )
            }
        }
    }

    /// The picture of the class being played, or empty (the application's own
    /// icon) when nobody is.
    pub fn picture(self) -> String {
        match self {
            Self::Choosing(_) => String::new(),
            Self::Playing { who, .. } | Self::Bargaining { who } | Self::Dead { who, .. } => {
                format!("{PICTURES}/{}.png?v={PICTURES_SUM}", who.class.def().key)
            }
        }
    }

    /// Both lines and the picture, with the clock counting from `since`.
    pub fn activity(self, since: Option<u64>) -> Activity {
        Activity {
            details: self.details(),
            state: self.state(),
            since,
            picture: self.picture(),
        }
    }
}

/// "Layer 2: Floor 3/5", and what the floor holds if it is not an ordinary
/// one.
fn floor_words(layer: u32, floor: u32, kind: Kind) -> String {
    let holds = match kind {
        Kind::Normal => "",
        Kind::SubBoss => " (sub-boss floor)",
        Kind::Boss => " (boss floor)",
    };
    format!("Layer {layer}: Floor {floor}/{FLOORS_PER_LAYER}{holds}")
}

/// The running game's link to Discord, and what it was last told. Off by
/// default: tests and the headless modes never open it, and an off one
/// does nothing that reaches outside the game.
#[derive(Debug, Default)]
pub struct Link {
    presence: Presence,
    /// What Discord was last told, or `None` while nothing is shown.
    told: Option<Doing>,
    /// The Unix second the game was opened: what the profile's clock counts
    /// from, so it shows time in the game and does not start again with each
    /// floor.
    since: Option<u64>,
}

impl Link {
    /// Tells Discord about the application `app_id`, the clock counting from
    /// now.
    pub fn open(app_id: u64) -> Self {
        Self::new(Presence::open(app_id), Some(crate::save::now()))
    }

    /// A link through `presence`, the clock counting from `since`.
    pub fn new(presence: Presence, since: Option<u64>) -> Self {
        Self {
            presence,
            told: None,
            since,
        }
    }

    /// Whether this was opened: whether anything said reaches Discord.
    #[cfg(test)]
    pub fn is_live(&self) -> bool {
        self.presence.is_live()
    }

    /// What the profile's clock counts from.
    #[cfg(test)]
    pub fn since(&self) -> Option<u64> {
        self.since
    }

    /// What was last asked to be shown, if anything is.
    #[cfg(test)]
    pub fn shown(&self) -> Option<&Activity> {
        self.presence.shown()
    }

    /// Once a tick: tells Discord what the player is `doing` if that has
    /// changed since it was last told, or takes the game off the profile
    /// while the setting is not `on`. Turned on again, it tells afresh.
    pub fn tell(&mut self, on: bool, doing: Doing) {
        if !on {
            if self.told.take().is_some() {
                self.presence.clear();
            }
            return;
        }
        if self.told != Some(doing) {
            self.presence.show(&doing.activity(self.since));
            self.told = Some(doing);
        }
    }
}

impl World {
    /// Tells Discord what the player is doing now, if the setting says to.
    pub(crate) fn tell_discord(&mut self) {
        let doing = Doing::of(self);
        self.discord.tell(self.prefs.values.discord, doing);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::run::Run;

    /// A link that is off, its clock counting from a made-up moment.
    fn link() -> Link {
        Link::new(Presence::default(), Some(1_700_000_000))
    }

    fn lines(world: &World) -> (Doing, String, String) {
        let doing = Doing::of(world);
        (doing, doing.details(), doing.state())
    }

    fn assert_fits(doing: Doing) {
        let (details, state) = (doing.details(), doing.state());
        let n = details.chars().count();
        assert!((2..=128).contains(&n), "{details:?}: {n}");
        let n = state.chars().count();
        assert!(n == 0 || (2..=128).contains(&n), "{state:?}: {n}");
    }

    #[test]
    fn a_menu_wins_over_the_town_behind_it() {
        let mut world = World::new(Run::at_depth(3, 1));
        world.enter_town(1);
        world.open_front();
        let (doing, details, state) = lines(&world);
        assert_eq!(doing, Doing::Choosing(Menu::Races));
        assert_eq!(details, "Choosing a class");
        assert_eq!(state, "");
        world.session.menu = Some(Menu::Characters);
        world.dealing = Some(Role::Merchant);
        let (doing, details, state) = lines(&world);
        assert_eq!(doing, Doing::Choosing(Menu::Characters));
        assert_eq!(details, "Choosing a character");
        assert_eq!(state, "");
        world.session.menu = Some(Menu::Leaderboard);
        world.session.past_runs = crate::save::past_samples();
        let (_, details, state) = lines(&world);
        assert_eq!(details, "Looking over past runs", "and no more of them");
        assert_eq!(state, "");
    }

    #[test]
    fn in_town_and_with_each_of_the_townsfolk() {
        let mut world = World::new(Run::at_depth(3, 1));
        world.enter_town(1);
        world.gain_xp(500);
        let level = world.character.level;
        assert!(level > 1);
        let who = Who {
            level,
            run_trait: None,
            race: Race::Human,
            class: Class::Barbarian,
        };
        let (doing, details, state) = lines(&world);
        assert_eq!(
            doing,
            Doing::Playing {
                at: Where::Town,
                dealing: None,
                who
            }
        );
        assert_eq!(details, "In Town");
        assert_eq!(state, format!("Lv. {level} Human Barbarian"));
        world.dealing = Some(Role::Merchant);
        let (doing, details, state) = lines(&world);
        assert_eq!(
            doing,
            Doing::Playing {
                at: Where::Town,
                dealing: Some(Role::Merchant),
                who
            }
        );
        assert_eq!(details, "Trading with the merchant");
        assert_eq!(state, format!("Lv. {level} Human Barbarian"));
        world.dealing = Some(Role::Trainer);
        let (_, details, state) = lines(&world);
        assert_eq!(details, "Learning from the trainer");
        assert_eq!(state, format!("Lv. {level} Human Barbarian"));
    }

    #[test]
    fn on_the_floors_of_a_layer() {
        let world = World::with_class(Run::at_depth(3, 1), Class::Mage);
        let (doing, details, state) = lines(&world);
        assert_eq!(
            doing,
            Doing::Playing {
                at: Where::Floor {
                    layer: 1,
                    floor: 1,
                    kind: Kind::Normal
                },
                dealing: None,
                who: Who {
                    level: 1,
                    run_trait: None,
                    race: Race::Human,
                    class: Class::Mage
                },
            }
        );
        assert_eq!(details, "Layer 1: Floor 1/5");
        assert_eq!(state, "Lv. 1 Human Mage");
        let world = World::with_class(Run::at_depth(3, 2), Class::Ranger);
        assert_eq!(lines(&world).1, "Layer 1: Floor 2/5 (sub-boss floor)");
        assert_eq!(lines(&world).2, "Lv. 1 Human Ranger");
        let world = World::new(Run::at_depth(3, 5));
        assert_eq!(lines(&world).1, "Layer 1: Floor 5/5 (boss floor)");
        // Deeper down.
        let world = World::new(Run::at_depth(3, 8));
        assert_eq!(lines(&world).1, "Layer 2: Floor 3/5");
        let world = World::new(Run::at_depth(3, 14));
        assert_eq!(lines(&world).1, "Layer 3: Floor 4/5 (sub-boss floor)");
    }

    #[test]
    fn who_is_played_is_told_by_level_trait_race_and_class() {
        let mut world = World::with_class(Run::at_depth(3, 6), Class::Swashbuckler);
        world.character.level = 12;
        world.character.race = Race::Skeleton;
        assert_eq!(lines(&world).2, "Lv. 12 Skeleton Swashbuckler");
        world.character.run_trait = Some(Trait::Captain);
        let (_, details, state) = lines(&world);
        assert_eq!(details, "Layer 2: Floor 1/5");
        assert_eq!(state, "Lv. 12 Captain Skeleton Swashbuckler");
    }

    #[test]
    fn the_picture_is_the_class_played_or_the_games_own() {
        for class in Class::ALL {
            let mut world = World::with_class(Run::at_depth(3, 1), class);
            let playing = Doing::of(&world).activity(None).picture;
            let file = playing.strip_prefix(PICTURES).expect("one of ours");
            let file = file
                .strip_suffix(&format!("?v={PICTURES_SUM}"))
                .expect("with the checksum");
            let here = format!("{}/../../assets/rpc{file}", env!("CARGO_MANIFEST_DIR"));
            assert!(std::path::Path::new(&here).is_file(), "no {file}");
            assert!(file.contains(class.def().key), "{file}");
            world.die();
            assert_eq!(Doing::of(&world).picture(), playing, "still theirs");
            // Back at the menus, over the same world.
            world.session.menu = Some(Menu::Characters);
            assert_eq!(Doing::of(&world).activity(None).picture, "");
        }
    }

    #[test]
    fn the_checksum_is_of_the_pictures_as_they_are() {
        // 32-bit FNV-1a over all of them, one after another.
        let mut sum: u32 = 0x811c_9dc5;
        for class in Class::ALL {
            let key = class.def().key;
            let file = format!("{}/../../assets/rpc/{key}.png", env!("CARGO_MANIFEST_DIR"));
            for byte in std::fs::read(&file).expect("the class's picture") {
                sum = (sum ^ u32::from(byte)).wrapping_mul(0x0100_0193);
            }
        }
        let sum = format!("{sum:08x}");
        assert_eq!(
            PICTURES_SUM, sum,
            "the pictures have changed: set PICTURES_SUM to \"{sum}\""
        );
    }

    #[test]
    fn a_death_says_where() {
        let mut world = World::new(Run::at_depth(3, 7));
        world.die();
        let (doing, details, state) = lines(&world);
        assert!(matches!(doing, Doing::Dead { .. }));
        assert_eq!(details, "Died on Layer 2: Floor 2/5 (sub-boss floor)");
        assert_eq!(state, "Lv. 1 Human Barbarian");
        let mut world = World::new(Run::at_depth(3, 1));
        world.enter_town(1);
        world.dealing = Some(Role::Trainer);
        world.die();
        assert_eq!(lines(&world).1, "Died in Town");
    }

    #[test]
    fn every_line_is_one_discord_takes() {
        let levels = [1, 2, 9, 10, 99, 1000, u32::MAX];
        let depths = [1, 2, 5, 6, 25, 1000, u32::MAX];
        let kinds = [Kind::Normal, Kind::SubBoss, Kind::Boss];
        let mut all = vec![
            Doing::Choosing(Menu::Characters),
            Doing::Choosing(Menu::Leaderboard),
            Doing::Choosing(Menu::Races),
            Doing::Choosing(Menu::Classes),
        ];
        for class in Class::ALL {
            for level in levels {
                let who = Who {
                    level,
                    run_trait: None,
                    race: Race::Human,
                    class,
                };
                let mut places = vec![Where::Town];
                for depth in depths {
                    for kind in kinds {
                        let run = Run::at_depth(0, depth);
                        places.push(Where::Floor {
                            layer: run.layer(),
                            floor: run.floor_in_layer(),
                            kind,
                        });
                    }
                }
                places.push(Where::Floor {
                    layer: u32::MAX,
                    floor: u32::MAX,
                    kind: Kind::SubBoss,
                });
                all.push(Doing::Bargaining { who });
                for at in places {
                    all.push(Doing::Dead { at, who });
                    for dealing in [None, Some(Role::Merchant), Some(Role::Trainer)] {
                        all.push(Doing::Playing { at, dealing, who });
                    }
                }
            }
        }
        for run_trait in Trait::ALL {
            for race in Race::ALL {
                let who = Who {
                    level: u32::MAX,
                    run_trait: Some(run_trait),
                    race,
                    class: run_trait.class(),
                };
                all.push(Doing::Playing {
                    at: Where::Town,
                    dealing: None,
                    who,
                });
            }
        }
        for doing in all {
            assert_fits(doing);
        }
    }

    #[test]
    fn the_same_is_told_once_and_a_change_at_once() {
        let mut link = link();
        let town = World::new(Run::at_depth(3, 1));
        let doing = Doing::of(&town);
        assert!(link.shown().is_none());
        link.tell(true, doing);
        let first = link.shown().cloned().expect("told");
        assert_eq!(first, doing.activity(Some(1_700_000_000)));
        assert_eq!(first.since, Some(1_700_000_000));
        // Told again: nothing new is made.
        link.tell(true, doing);
        assert_eq!(link.shown(), Some(&first));
        assert_eq!(link.told, Some(doing));
        // A change is told.
        let deeper = Doing::of(&World::new(Run::at_depth(3, 5)));
        link.tell(true, deeper);
        let shown = link.shown().expect("told");
        assert_eq!(shown.details, "Layer 1: Floor 5/5 (boss floor)");
        assert_eq!(shown.since, Some(1_700_000_000), "the clock runs on");
    }

    #[test]
    fn turned_off_it_clears_and_turned_on_it_tells_again() {
        let mut link = link();
        let doing = Doing::Choosing(Menu::Characters);
        link.tell(true, doing);
        assert!(link.shown().is_some());
        link.tell(false, doing);
        assert!(link.shown().is_none());
        assert_eq!(link.told, None);
        // Off, nothing is told whatever the player does.
        link.tell(false, Doing::Choosing(Menu::Classes));
        assert!(link.shown().is_none());
        // Back on: told what is now, though it is what was told before.
        link.tell(true, doing);
        assert_eq!(link.shown().unwrap().details, "Choosing a character");
        assert_eq!(link.since(), Some(1_700_000_000));
    }

    #[test]
    fn nothing_that_names_the_player_is_told() {
        let mut world = World::new(Run::at_depth(0x5EED_1234, 3));
        world.character.name = "Someone Particular".to_string();
        for doing in [Doing::of(&world), {
            world.die();
            Doing::of(&world)
        }] {
            let text = format!("{} {}", doing.details(), doing.state());
            assert!(!text.contains("Someone"), "{text}");
            assert!(!text.contains(&world.run.seed.to_string()), "{text}");
        }
    }
}
