//! Command-line options.

use std::path::PathBuf;

use anyhow::{Context, Result, bail};

use crate::{altars::Bargain, race_ui, races::Race, relics::Relic, tabs::Tab};

pub const USAGE: &str = "\
usage: game [--seed <u64>] [--depth <n>] [--screenshot <file.png>] [--pos <x> <z>] [--yaw <degrees>] [--map] [--reveal] [--open-doors] [--model <name>] [--pose <name>] [--wield <weapon>] [--swing <0..1>] [--clock <seconds>] [--inventory] [--character] [--page <stats|perks|bonuses>] [--loot] [--altar] [--waystone] [--enchanted] [--hold <name>] [--rarity <name>] [--relic <name>] [--xp <n>] [--skills] [--perks <first|second>] [--coins <n>] [--name <name>] [--race <name>] [--class <name>] [--trait <name>] [--trait-count <n>] [--specialty <weapon>] [--no-permadeath] [--town] [--shop] [--trainer] [--jeweller] [--valuables] [--attack <seconds>] [--use-skill <z|x>] [--meet <kinds>] [--spring] [--trap <darts|spikes|flame|gas>] [--wait <seconds>] [--dead] [--rested <short|long>] [--resting <short|long>] [--explored] [--bargain <name>] [--map-screen] [--map-side] [--settings] [--lines <n>] [--race-select] [--class-select] [--saves] [--leaderboard] [--daily] [--update <out|getting|failed>] [--light <torch|lantern>] [--sounds <dir>] [--zoom <k>] [--aim <0..1>] [--wares <file.png>] [--moves <file.png>] [--textures <file.png>] [--layer <name>]

  --seed <u64>          run seed (default: a new one each game; 1 with
                        --screenshot or --map, so they come out the same)
  --depth <n>           start on this floor of the dungeon, counted from the
                        top. Without it the game starts in the town; the
                        modes that picture or print a floor start on floor 1
  --screenshot <path>   render one 1280x720 frame to a PNG and exit
  --pos <x> <z>         start position in tile units, e.g. 10.5 4.5 is the
                        centre of tile (10, 4); default: the floor entrance
  --yaw <degrees>       facing: 0 north (towards row 0), 90 east, 180 south;
                        default: the most open direction from the start
  --map                 print the floor as text and exit (o barrel, x crate,
                        u urn, T table, h chair, H bookshelf, $ coffer,
                        % reliquary, A altar)
  --reveal              start with every secret door already found
  --open-doors          start with every gate and barred door already open
  --name <name>         begin a new run at once as a character of this name:
                        up to 16 letters, figures, marks and spaces
  --race <name>         begin a new run at once as a human, elf, skeleton,
                        gnome, goblin or orc (human unless told)
  --class <name>        begin a new run at once as barbarian, ranger, mage,
                        monk, apprentice, necromancer, swashbuckler or
                        rogue, without the screens that choose one (as do
                        --depth, --pos, --town, --xp, --skills, --perks,
                        --coins, --loot, --altar, --waystone, --enchanted,
                        --hold, --relic, --explored, --reveal, --open-doors
                        and --no-permadeath, as a barbarian unless told)
  --trait <name>        begin that run with a trait of the class's: bloodinfused
                        or alexithymia (barbarian), big-game-hunter (ranger),
                        powersurge or believer (mage), ironfist or
                        masters-disciple (monk), well-disciplined or
                        spell-specialization (apprentice), gravelord
                        (necromancer), captain or parrrley (swashbuckler),
                        barter or thief (rogue). Without --class, as the
                        class whose trait it is
  --trait-count <n>     with --trait: start with the trait having counted
                        this much already (rage stored, kills stacked,
                        surges taken, floors completed), to see it at work
  --specialty <weapon>  begin that run as an apprentice who has made this
                        kind of weapon their own: sword, axe, mace, bow,
                        staff or wand (with the trait spell-specialization,
                        staff or wand alone)
  --no-permadeath       begin that run as a character death is not the end
                        of: who falls wakes in the town
  --attack <seconds>    with --screenshot: attack again and again for this long
                        first (light swings, or shots), to picture a swing or
                        a shot in flight
  --meet <kinds>        with --screenshot: put these enemies before the player,
                        awake and after them, four tiles off and side by
                        side: one or more kinds by name with commas between
                        (wight, spider,spider,spider, imp, gaoler, ghoul...),
                        an elite with -elite after it; --pos and --yaw say
                        where the player stands to meet them
  --spring              with --screenshot: spring the trap nearest the
                        player, one being laid before them on a floor that
                        has none; with --wait 0.45 its first dart is in the
                        air, and without --wait its plate is still up
  --trap <kind>         with --spring: what that trap is, whatever it was:
                        darts, spikes, flame or gas
  --wait <seconds>      with --screenshot: let the game run on for this long
                        with nothing pressed before the picture is taken, to
                        picture what was met part way through its fight
  --dead                with --screenshot: picture the death screen: once all
                        else asked for is done the player is slain where they
                        stand, and the pause before a key is taken has run out
  --rested <which>      start as if just up from a short or a long rest: the
                        rest spent, its buff on with its whole time to run,
                        so its mark on the HUD and the attributes it raises
                        can be seen
  --resting <which>     with --screenshot: hold down the key of the short or
                        the long rest, for the --wait seconds if given, else
                        until the rest is half done, to picture the key part
                        held (under 0.8), the rest under way or the player
                        just up from it; nothing may forbid the rest
  --use-skill <key>     with --screenshot: start with the class's skills (as
                        --skills does), press the skill on this key, z or x,
                        and let the game run on for the --attack seconds if
                        given (no attack is made), else half a second, so
                        the skill can be pictured at work and its well lit
                        or cooling down
  --inventory           with --screenshot: picture the inventory screen open
  --character           with --screenshot: picture the character screen open
                        (it is this one that shows if --inventory is given
                        too)
  --page <name>         which page of the character screen to picture: stats
                        (the default), perks or bonuses
  --loot                slay every enemy and open every chest on the floor
                        first, so all their loot lies about to be seen
  --altar               stand an altar before the player, in reach, on a floor
                        that has none, to see it and try it out; it needs a
                        floor of the dungeon (--depth) and open ground ahead
  --waystone            start with a waystone on the belt, to try one out;
                        with --screenshot one is set down first, so its
                        portal stands open ahead to be seen
  --enchanted           dress the character in rare, epic and legendary gear
                        made for the floor, a piece for every slot, so
                        enchants can be seen worn and at work
  --hold <name>         start with this weapon in hand, by the name of its
                        form (sword, executioner, repeater), to see it held
  --rarity <name>       with --hold: the weapon as one of this rarity is
                        made (common, uncommon, rare, epic or legendary;
                        common unless told)
  --relic <name>        start with this relic worn, whatever is in its way
                        put in the pack: homeward, twinspite, thirdfall,
                        open-vein, tollkeeper, unburied, mirrorwall,
                        hollow-hand, gravewalker, winterhem, red-tithe or
                        second-grave
  --xp <n>              start with this much experience already gained, so
                        levels, points to spend and the level-up can be seen
  --skills              start with the class's two skills trained and on their
                        keys (Z and X), ready, the character raised to the
                        level they ask for if short of it, so they can be
                        tried and their wells on the HUD seen
  --perks <which>       start with everything the class can learn trained, at
                        level 20: of each two that close one another the
                        first or the second, so what they do can be seen
  --coins <n>           start with this much coin in the purse
  --town                start in the town, not on a floor of the dungeon;
                        with --depth, its portal leads to that floor
  --shop                with --screenshot: picture the merchant's screen
                        open, in the town
  --trainer             with --screenshot: picture the trainer's screen
                        open, in the town
  --jeweller            with --screenshot: picture the jeweller's screen
                        open, in the town
  --valuables           start with a valuable of every kind in the pack,
                        one of each rarity among them
  --explored            start with the floor already explored, so the map
                        is filled in
  --bargain <name>      with --screenshot: picture the card of an altar that
                        offers this bargain: flesh, breath, relic, mark,
                        lure, exchange, purse or bell (a relic only from
                        floor 3)
  --map-screen          with --screenshot: picture the full map open
  --map-side            with --screenshot: picture the side map up, laid over
                        the right of the view
  --settings            with --screenshot: picture the pause screen and its
                        settings open (at their defaults; the player's own
                        settings file is never read or written headless);
                        with --saves, the settings over the characters screen
  --lines <n>           with --screenshot: draw the world in this many lines
                        of pixels, as the Screen lines setting does, the HUD
                        and screens sharp over it (720, 540, 480 or 360; any
                        other number takes the nearest; native, the default,
                        draws it at the picture's own size)
  --race-select         with --screenshot: picture the race screen, where a
                        new character is named, up over the town, with
                        the --race and the --name given
  --class-select        with --screenshot: picture the class screen, which
                        starts a run, up over the town
  --saves               with --screenshot: picture the characters screen
                        up over the town, listing made-up saves (the
                        player's own are never read headless)
  --leaderboard         with --screenshot: picture the leaderboard up over
                        the town, listing made-up past runs (the player's
                        own are never read headless)
  --daily               with --leaderboard: its Daily tab; with
                        --class-select: the daily dungeon's, of 1 January
                        2027
  --update <which>      with --race-select, --class-select, --saves or
                        --leaderboard: with the card that tells of a newer
                        release up over it, made up: one that is out, being
                        fetched (getting) or that failed; nothing is looked
                        for
  --light <which>       start with a torch (in the off hand) or a lantern
                        (at the belt) equipped, whatever was in its way
                        put in the pack; without a light of their own only
                        the wall torches light the dungeon for the player
  --swing <0..1>        with --screenshot: picture the sword this far through a swing
  --clock <seconds>     with --screenshot: picture the world with its clock at
                        this many seconds, nothing else moved on: what
                        flickers, breathes or shimmers is where it is then
  --model <name>        with --screenshot: picture one model on a bare stage
                        (skeleton, rat, ghoul, bloat, gaoler, brute, lord,
                        tomb-guardian, bone-abbot, broodmother, cave-troll,
                        wight, spider, imp, mimic, mourner, grub,
                        slag-golem, cinder-drake,
                        chest, sword, ...; skeleton-elite, rat-elite, ghoul-elite,
                        bloat-elite, wight-elite, imp-elite for elites); --yaw
                        then turns the model instead of the player
  --pose <name>         with --model: picture a creature in a pose (stand, walk,
                        stride, run, windup, strike, through, gather, brace,
                        charge, hurt, stagger, swell, dying, dead, guard, and for a
                        boss's feats slam, spell and summons, each also
                        with -up for the moment before, and mend for one
                        home again and mending; for the gaoler hook-up,
                        hook, haul and drag; windup-2, strike-2
                        and through-2 are the other way a sword or a spear
                        is used; and for a spider sidle, circling, and
                        spring, springing back from its bite; back is going
                        backwards, and scoop, lob-up and lob an imp's
                        throw, and blink-up and blink one gathered in to
                        blink and flung open where it comes out; keen,
                        dive, erupt and breath are the mourner's, the grub's
                        and the drake's own, and idle a mimic shut; jab,
                        lunge, sweep, crush and double are its other blows,
                        each also with -up and -through); without
                        --model, with --swing: picture an active skill instead of a
                        swing (whirl, war-cry, volley, piercing-shot, nova,
                        blink, palm-strike, iron-body, master-stroke,
                        second-nature, death-mark, unbind, lunge, en-garde,
                        shadowstep, coup-de-grace)
  --wield <weapon>      with --model skeleton: picture it carrying a sword, axe,
                        mace, greataxe, warhammer, quarterstaff, spear, bow,
                        crossbow, staff or wand (standing, unless --pose
                        says otherwise)
  --zoom <k>            with --model: move in until the model fills the
                        picture (1), or closer still (2 shows half of it, ...)
  --aim <0..1>          with --zoom: the height on the model to centre on,
                        0 its foot, 1 its top (default 0.5)
  --wares <path>        write the inventory's picture of every weapon, piece
                        of gear and other thing side by side to a PNG, print
                        their names in order and exit (no window); with
                        --model <part>, only those whose name holds it
  --moves <path>        picture everything the weapon in hand does, a row to
                        each move and a column to each moment, to a PNG,
                        print what the rows are and exit (no window); with
                        --hold, that weapon's
  --textures <path>     write every texture layer side by side to a PNG and
                        exit (no window)
  --layer <name>        with --textures: write only this layer, repeated
                        twice each way to show how it tiles (wall, floor,
                        bone, skin-skeleton, gear, ...)
  --sounds <dir>        render every sound effect to WAV files in this folder,
                        with a short mixed fight as scene.wav, print their
                        measurements and exit (no window, no audio device)
  -h, --help            show this help";

#[derive(Debug, Clone, PartialEq, Default)]
pub struct Options {
    /// The run seed, if one was given; without it the game picks one.
    pub seed: Option<u64>,
    /// The floor to start on, if one was asked for.
    pub depth: Option<u32>,
    pub screenshot: Option<PathBuf>,
    pub pos: Option<(f32, f32)>,
    pub yaw_degrees: Option<f32>,
    pub map: bool,
    pub reveal: bool,
    /// Begin with every gate and barred door open.
    pub open_doors: bool,
    pub model: Option<String>,
    pub pose: Option<String>,
    pub wield: Option<String>,
    /// A torch or a lantern to start with, equipped.
    pub light: Option<crate::items::LightSource>,
    pub swing: Option<f32>,
    pub clock: Option<f32>,
    pub inventory: bool,
    /// Picture the character screen.
    pub character: bool,
    /// The page of it, if not the first.
    pub page: Option<Tab>,
    pub loot: bool,
    /// Stand an altar before the player if the floor has none.
    pub altar: bool,
    pub waystone: bool,
    pub enchanted: bool,
    /// The form of weapon to start with in hand.
    pub hold: Option<crate::forms::Form>,
    /// The rarity that weapon is made as.
    pub rarity: Option<crate::items::Rarity>,
    /// The relic to start with, worn.
    pub relic: Option<Relic>,
    pub xp: Option<u64>,
    /// Start with the class's skills trained.
    pub skills: bool,
    /// Start with every perk of the class trained, and of each pick the
    /// first (0) or the second (1).
    pub perks: Option<usize>,
    pub coins: Option<u64>,
    pub town: bool,
    pub shop: bool,
    pub trainer: bool,
    /// Picture the jeweller's screen.
    pub jeweller: bool,
    /// Start with a valuable of every kind in the pack.
    pub valuables: bool,
    /// What the character to start with is called.
    pub name: Option<String>,
    pub race: Option<Race>,
    pub class: Option<String>,
    /// The trait to start with, as named on the command line.
    pub run_trait: Option<String>,
    /// How much that trait has counted up already.
    pub trait_count: Option<u32>,
    /// The kind of weapon the Apprentice makes their own, as named on the
    /// command line.
    pub specialty: Option<String>,
    /// Begin the run as a character death is not the end of.
    pub no_permadeath: bool,
    pub attack: Option<f32>,
    /// The enemies to put before the player, as named on the command line.
    pub meet: Option<String>,
    /// Spring the trap nearest the player.
    pub spring: bool,
    /// What kind that trap is to be.
    pub trap: Option<crate::traps::TrapKind>,
    /// Seconds to let the game run on, nothing pressed, before the picture.
    pub wait: Option<f32>,
    /// Picture the death screen.
    pub dead: bool,
    /// The rest the character starts just up from.
    pub rested: Option<crate::rest::Kind>,
    /// The rest whose key is held down before the picture is taken.
    pub resting: Option<crate::rest::Kind>,
    /// The skill slot to press before the picture is taken.
    pub use_skill: Option<usize>,
    pub explored: bool,
    /// The bargain to picture an altar's card with.
    pub bargain: Option<Bargain>,
    pub map_screen: bool,
    /// Picture the side map up.
    pub map_side: bool,
    pub settings: bool,
    /// The screen lines to picture the world in, if asked for: `Some(None)`
    /// is native, the picture's own size.
    pub lines: Option<Option<u32>>,
    pub race_select: bool,
    pub class_select: bool,
    pub saves: bool,
    pub leaderboard: bool,
    pub daily: bool,
    /// What the card of a newer release tells, up over any of those.
    pub update: Option<crate::update::Word>,
    pub sounds: Option<PathBuf>,
    pub zoom: Option<f32>,
    pub aim: Option<f32>,
    pub textures: Option<PathBuf>,
    /// Write the inventory's pictures to this file.
    pub wares: Option<PathBuf>,
    /// Where to picture every move of the weapon in hand.
    pub moves: Option<PathBuf>,
    pub layer: Option<String>,
    pub help: bool,
}

/// Parses arguments (without the program name).
pub fn parse(args: impl IntoIterator<Item = String>) -> Result<Options> {
    let mut opts = Options::default();
    let mut args = args.into_iter();
    while let Some(arg) = args.next() {
        let mut value = |name: &str| args.next().with_context(|| format!("{name} needs a value"));
        match arg.as_str() {
            "--seed" => {
                let v = value("--seed")?;
                opts.seed = Some(
                    v.parse()
                        .with_context(|| format!("--seed: {v:?} is not a u64"))?,
                );
            }
            "--depth" => {
                let v = value("--depth")?;
                opts.depth =
                    Some(v.parse().ok().filter(|&d: &u32| d >= 1).with_context(|| {
                        format!("--depth: {v:?} is not a whole number from 1 up")
                    })?);
            }
            "--screenshot" => opts.screenshot = Some(PathBuf::from(value("--screenshot")?)),
            "--pos" => {
                let x = parse_f32("--pos x", &value("--pos")?)?;
                let z = parse_f32("--pos z", &value("--pos")?)?;
                opts.pos = Some((x, z));
            }
            "--yaw" => opts.yaw_degrees = Some(parse_f32("--yaw", &value("--yaw")?)?),
            "--map" => opts.map = true,
            "--inventory" => opts.inventory = true,
            "--character" => opts.character = true,
            "--page" => {
                let v = value("--page")?;
                let mut pages = Tab::ALL.into_iter().skip(1);
                let page = pages.find(|t| t.name().eq_ignore_ascii_case(&v));
                opts.page =
                    Some(page.with_context(|| {
                        format!("--page: {v:?} is not stats, perks or bonuses")
                    })?);
            }
            "--loot" => opts.loot = true,
            "--altar" => opts.altar = true,
            "--waystone" => opts.waystone = true,
            "--enchanted" => opts.enchanted = true,
            "--hold" => {
                let v = value("--hold")?;
                opts.hold = Some(
                    crate::forms::Form::ALL
                        .iter()
                        .copied()
                        .find(|f| f.name().eq_ignore_ascii_case(&v))
                        .with_context(|| format!("--hold: no weapon is called {v:?}"))?,
                );
            }
            "--rarity" => {
                let v = value("--rarity")?;
                opts.rarity = Some(
                    crate::items::Rarity::ALL
                        .into_iter()
                        .find(|r| r.def().name.eq_ignore_ascii_case(&v))
                        .with_context(|| format!("--rarity: no rarity is called {v:?}"))?,
                );
            }
            "--relic" => {
                let v = value("--relic")?;
                opts.relic = Some(Relic::from_key(&v.to_ascii_lowercase()).with_context(|| {
                    let keys = Relic::ALL.map(|r| r.def().key);
                    format!("--relic: {v:?} is not {}", one_of(&keys))
                })?);
            }
            "--xp" => {
                let v = value("--xp")?;
                opts.xp = Some(
                    v.parse()
                        .with_context(|| format!("--xp: {v:?} is not a whole number from 0 up"))?,
                );
            }
            "--skills" => opts.skills = true,
            "--perks" => {
                let v = value("--perks")?;
                let which = ["first", "second"].iter().position(|w| *w == v);
                opts.perks =
                    Some(which.with_context(|| format!("--perks: {v:?} is not first or second"))?);
            }
            "--coins" => {
                let v = value("--coins")?;
                opts.coins =
                    Some(v.parse().with_context(|| {
                        format!("--coins: {v:?} is not a whole number from 0 up")
                    })?);
            }
            "--town" => opts.town = true,
            "--shop" => opts.shop = true,
            "--trainer" => opts.trainer = true,
            "--jeweller" => opts.jeweller = true,
            "--valuables" => opts.valuables = true,
            "--explored" => opts.explored = true,
            "--bargain" => {
                let v = value("--bargain")?;
                opts.bargain = Some(Bargain::from_key(&v).with_context(|| {
                    let keys = Bargain::ALL.map(|b| b.def().key);
                    format!("--bargain: {v:?} is not {}", one_of(&keys))
                })?);
            }
            "--map-screen" => opts.map_screen = true,
            "--map-side" => opts.map_side = true,
            "--settings" => opts.settings = true,
            "--lines" => {
                let v = value("--lines")?;
                opts.lines = Some(crate::settings::parse_screen_lines(&v).with_context(|| {
                    format!("--lines: {v:?} is not native or a number of lines")
                })?);
            }
            "--race-select" => opts.race_select = true,
            "--class-select" => opts.class_select = true,
            "--saves" => opts.saves = true,
            "--leaderboard" => opts.leaderboard = true,
            "--daily" => opts.daily = true,
            "--update" => {
                use crate::update::Word;
                let version = "0.6.0".to_string();
                opts.update = Some(match value("--update")?.as_str() {
                    "out" => Word::Out(version),
                    "getting" => Word::Getting(version, 42),
                    "failed" => Word::Failed(version, "the download failed".into()),
                    other => bail!("--update: {other:?} is not out, getting or failed"),
                })
            }
            "--name" => {
                let v = value("--name")?;
                let name = v.trim();
                if !race_ui::is_name(name) {
                    bail!(
                        "--name: {v:?} is not 1 to {} plain letters, figures, marks and spaces",
                        race_ui::NAME_MAX
                    );
                }
                opts.name = Some(name.to_string());
            }
            "--race" => {
                let v = value("--race")?;
                opts.race = Some(Race::from_key(&v.to_ascii_lowercase()).with_context(|| {
                    let keys = Race::ALL.map(|r| r.def().key);
                    format!("--race: {v:?} is not {}", one_of(&keys))
                })?);
            }
            "--class" => opts.class = Some(value("--class")?),
            "--trait" => opts.run_trait = Some(value("--trait")?),
            "--specialty" => opts.specialty = Some(value("--specialty")?),
            "--no-permadeath" => opts.no_permadeath = true,
            "--trait-count" => {
                let v = value("--trait-count")?;
                opts.trait_count = Some(v.parse().with_context(|| {
                    format!("--trait-count: {v:?} is not a whole number from 0 up")
                })?);
            }
            "--attack" => opts.attack = Some(parse_f32("--attack", &value("--attack")?)?),
            "--meet" => opts.meet = Some(value("--meet")?),
            "--wait" => opts.wait = Some(parse_f32("--wait", &value("--wait")?)?),
            "--spring" => opts.spring = true,
            "--trap" => {
                let v = value("--trap")?;
                let kinds = crate::traps::TrapKind::ALL;
                opts.trap = Some(kinds.into_iter().find(|k| k.name() == v).with_context(|| {
                    let names = kinds.map(|k| k.name());
                    format!("--trap: {v:?} is not {}", one_of(&names))
                })?);
            }
            "--dead" => opts.dead = true,
            "--rested" => opts.rested = Some(parse_rest("--rested", &value("--rested")?)?),
            "--resting" => opts.resting = Some(parse_rest("--resting", &value("--resting")?)?),
            "--use-skill" => {
                let v = value("--use-skill")?;
                let keys = crate::skills::KEY_NAMES;
                opts.use_skill = Some(
                    keys.iter()
                        .position(|k| k.eq_ignore_ascii_case(&v))
                        .with_context(|| format!("--use-skill: {v:?} is not z or x"))?,
                );
            }
            "--reveal" => opts.reveal = true,
            "--open-doors" => opts.open_doors = true,
            "--model" => opts.model = Some(value("--model")?),
            "--pose" => opts.pose = Some(value("--pose")?),
            "--wield" => opts.wield = Some(value("--wield")?),
            "--light" => {
                opts.light = Some(match value("--light")?.as_str() {
                    "torch" => crate::items::LightSource::Torch,
                    "lantern" => crate::items::LightSource::Lantern,
                    other => bail!("--light: {other:?} is not torch or lantern"),
                })
            }
            "--swing" => opts.swing = Some(parse_f32("--swing", &value("--swing")?)?),
            "--clock" => opts.clock = Some(parse_f32("--clock", &value("--clock")?)?),
            "--sounds" => opts.sounds = Some(PathBuf::from(value("--sounds")?)),
            "--zoom" => {
                let v = value("--zoom")?;
                opts.zoom = Some(
                    parse_f32("--zoom", &v)
                        .ok()
                        .filter(|k| *k > 0.0)
                        .with_context(|| format!("--zoom: {v:?} is not a number above 0"))?,
                );
            }
            "--aim" => opts.aim = Some(parse_f32("--aim", &value("--aim")?)?),
            "--wares" => opts.wares = Some(PathBuf::from(value("--wares")?)),
            "--moves" => opts.moves = Some(PathBuf::from(value("--moves")?)),
            "--textures" => opts.textures = Some(PathBuf::from(value("--textures")?)),
            "--layer" => opts.layer = Some(value("--layer")?),
            "-h" | "--help" => opts.help = true,
            other => bail!("unknown argument {other:?}"),
        }
    }
    Ok(opts)
}

fn parse_f32(name: &str, v: &str) -> Result<f32> {
    let f: f32 = v
        .parse()
        .with_context(|| format!("{name}: {v:?} is not a number"))?;
    if !f.is_finite() {
        bail!("{name}: {v:?} is not a finite number");
    }
    Ok(f)
}

/// One of the two rests, by its word.
fn parse_rest(name: &str, v: &str) -> Result<crate::rest::Kind> {
    match v {
        "short" => Ok(crate::rest::Kind::Short),
        "long" => Ok(crate::rest::Kind::Long),
        other => bail!("{name}: {other:?} is not short or long"),
    }
}

/// `words` as a choice in a sentence: "a, b or c".
pub fn one_of(words: &[&str]) -> String {
    match words {
        [] => String::new(),
        [one] => one.to_string(),
        [rest @ .., last] => format!("{} or {last}", rest.join(", ")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_of_says_a_choice() {
        assert_eq!(one_of(&[]), "");
        assert_eq!(one_of(&["mage"]), "mage");
        assert_eq!(one_of(&["ranger", "mage"]), "ranger or mage");
        assert_eq!(
            one_of(&["barbarian", "ranger", "mage"]),
            "barbarian, ranger or mage"
        );
    }

    fn p(args: &[&str]) -> Result<Options> {
        parse(args.iter().map(|s| s.to_string()))
    }

    #[test]
    fn defaults() {
        assert_eq!(p(&[]).unwrap(), Options::default());
        assert_eq!(p(&[]).unwrap().seed, None, "no seed unless one is given");
        assert_eq!(p(&["--seed", "1"]).unwrap().seed, Some(1));
    }

    #[test]
    fn all_options() {
        let o = p(&[
            "--seed",
            "42",
            "--depth",
            "7",
            "--screenshot",
            "out.png",
            "--pos",
            "3.5",
            "-2",
            "--yaw",
            "90",
        ])
        .unwrap();
        assert_eq!(o.seed, Some(42));
        assert_eq!(o.depth, Some(7));
        assert_eq!(p(&[]).unwrap().depth, None);
        assert_eq!(o.screenshot, Some(PathBuf::from("out.png")));
        assert_eq!(o.pos, Some((3.5, -2.0)));
        assert_eq!(o.yaw_degrees, Some(90.0));
        assert!(!o.loot);
        assert!(p(&["--loot", "--inventory"]).unwrap().loot);
        assert!(USAGE.contains("\n  --loot "));
        assert!(!o.character);
        let shown = p(&["--character"]).unwrap();
        assert!(shown.character && !shown.inventory);
        assert!(p(&["--character", "mage"]).is_err(), "it takes no value");
        assert_eq!(p(&["--page", "perks"]).unwrap().page, Some(Tab::Perks));
        assert!(p(&["--page", "inventory"]).is_err() && p(&["--page"]).is_err());
        assert!(USAGE.contains("\n  --character ") && USAGE.contains("[--character]"));
        assert!(!o.waystone);
        assert!(p(&["--waystone"]).unwrap().waystone);
        assert!(USAGE.contains("\n  --waystone "));
        assert!(!o.enchanted);
        assert!(p(&["--enchanted"]).unwrap().enchanted);
        assert!(USAGE.contains("\n  --enchanted "));
        assert_eq!(o.hold, None);
        for &form in crate::forms::Form::ALL {
            assert_eq!(p(&["--hold", form.name()]).unwrap().hold, Some(form));
        }
        assert!(p(&["--hold", "spoon"]).is_err());
        assert!(p(&["--hold"]).is_err());
        assert!(USAGE.contains("\n  --hold <name> "));
        assert_eq!(o.rarity, None);
        for rarity in crate::items::Rarity::ALL {
            let got = p(&["--rarity", rarity.def().name]).unwrap().rarity;
            assert_eq!(got, Some(rarity));
        }
        assert!(p(&["--rarity", "shiny"]).is_err());
        assert!(USAGE.contains("\n  --rarity <name> "));
        assert_eq!(o.relic, None);
        for relic in Relic::ALL {
            let key = relic.def().key;
            assert_eq!(p(&["--relic", key]).unwrap().relic, Some(relic));
            assert!(USAGE.contains(key), "{key}");
        }
        assert!(p(&["--relic", "spoon"]).is_err() && p(&["--relic"]).is_err());
        assert!(USAGE.contains("\n  --relic <name> ") && USAGE.contains("[--relic <name>]"));
        let o = p(&["--explored", "--map-screen"]).unwrap();
        assert!(o.explored && o.map_screen);
        assert!(
            !p(&["--map"]).unwrap().map_screen,
            "--map prints the floor as text"
        );
        assert!(p(&["--map-side"]).unwrap().map_side && !o.map_side);
        assert!(USAGE.contains("\n  --map-side ") && USAGE.contains("[--map-side]"));
        assert!(USAGE.contains("\n  --explored ") && USAGE.contains("\n  --map-screen "));
        assert_eq!(o.bargain, None);
        for bargain in Bargain::ALL {
            let key = bargain.def().key;
            assert_eq!(p(&["--bargain", key]).unwrap().bargain, Some(bargain));
            assert!(USAGE.contains(key), "{key}");
        }
        assert!(p(&["--bargain"]).is_err() && p(&["--bargain", "soul"]).is_err());
        assert!(USAGE.contains("\n  --bargain <name> ") && USAGE.contains("[--bargain <name>]"));
        assert_eq!(p(&["--xp", "383"]).unwrap().xp, Some(383));
        assert_eq!(p(&[]).unwrap().xp, None);
        assert!(USAGE.contains("\n  --xp <n> ") && USAGE.contains("[--xp <n>]"));
        assert!(p(&["--skills"]).unwrap().skills && !p(&[]).unwrap().skills);
        assert!(USAGE.contains("\n  --skills ") && USAGE.contains("[--skills]"));
        assert!(p(&["--skills", "2"]).is_err(), "it takes no value");
        assert_eq!(p(&["--perks", "first"]).unwrap().perks, Some(0));
        assert_eq!(p(&["--perks", "second"]).unwrap().perks, Some(1));
        assert!(p(&["--perks", "both"]).is_err() && p(&["--perks"]).is_err());
        assert!(
            USAGE.contains("\n  --perks <which> ") && USAGE.contains("[--perks <first|second>]")
        );
        assert_eq!(p(&["--use-skill", "z"]).unwrap().use_skill, Some(0));
        assert_eq!(p(&["--use-skill", "X"]).unwrap().use_skill, Some(1));
        assert_eq!(p(&[]).unwrap().use_skill, None);
        let o = p(&["--use-skill", "x", "--attack", "2"]).unwrap();
        assert_eq!((o.use_skill, o.attack), (Some(1), Some(2.0)));
        assert!(USAGE.contains("\n  --use-skill <key> "));
        let o = p(&["--meet", "imp,ghoul-elite", "--wait", "1.5"]).unwrap();
        assert_eq!(
            (o.meet.as_deref(), o.wait),
            (Some("imp,ghoul-elite"), Some(1.5))
        );
        assert_eq!((p(&[]).unwrap().meet, p(&[]).unwrap().wait), (None, None));
        assert!(p(&["--meet"]).is_err() && p(&["--wait", "soon"]).is_err());
        assert!(USAGE.contains("\n  --meet <kinds> ") && USAGE.contains("[--meet <kinds>]"));
        assert!(USAGE.contains("\n  --wait <seconds> ") && USAGE.contains("[--wait <seconds>]"));
        assert!(USAGE.contains("[--use-skill <z|x>]"));
        use crate::rest::Kind;
        let o = p(&["--rested", "long", "--resting", "short"]).unwrap();
        assert_eq!((o.rested, o.resting), (Some(Kind::Long), Some(Kind::Short)));
        let o = p(&["--rested", "short", "--resting", "long"]).unwrap();
        assert_eq!((o.rested, o.resting), (Some(Kind::Short), Some(Kind::Long)));
        let o = p(&[]).unwrap();
        assert_eq!((o.rested, o.resting), (None, None));
        for flag in ["--rested", "--resting"] {
            assert!(p(&[flag]).is_err() && p(&[flag, "nap"]).is_err(), "{flag}");
            assert!(USAGE.contains(&format!("\n  {flag} <which> ")), "{flag}");
            assert!(USAGE.contains(&format!("[{flag} <short|long>]")), "{flag}");
        }
        // --pose names a skill too, pictured with --swing.
        let o = p(&["--pose", "war-cry", "--swing", "0.3"]).unwrap();
        assert_eq!((o.pose.as_deref(), o.swing), (Some("war-cry"), Some(0.3)));
        assert_eq!(p(&["--clock", "2.5"]).unwrap().clock, Some(2.5));
        assert!(p(&["--clock"]).is_err());
        for skill in crate::skills::Skill::ALL {
            let name = skill.def().name.to_ascii_lowercase().replace(' ', "-");
            assert!(USAGE.contains(&name), "{name} is not in the --pose help");
        }
        assert_eq!(p(&["--coins", "250"]).unwrap().coins, Some(250));
        assert_eq!(p(&[]).unwrap().coins, None);
        assert!(USAGE.contains("\n  --coins <n> ") && USAGE.contains("[--coins <n>]"));
        let o = p(&["--town", "--shop", "--trainer"]).unwrap();
        assert!(o.town && o.shop && o.trainer);
        let o = p(&[]).unwrap();
        assert!(!o.town && !o.shop && !o.trainer);
        for flag in ["--town", "--shop", "--trainer"] {
            assert!(USAGE.contains(&format!("\n  {flag} ")), "{flag}");
            assert!(USAGE.contains(&format!("[{flag}]")), "{flag}");
        }
        assert!(p(&["--settings"]).unwrap().settings && !p(&[]).unwrap().settings);
        assert!(USAGE.contains("\n  --settings ") && USAGE.contains("[--settings]"));
        assert_eq!(p(&[]).unwrap().lines, None);
        assert_eq!(p(&["--lines", "360"]).unwrap().lines, Some(Some(360)));
        assert_eq!(p(&["--lines", "600"]).unwrap().lines, Some(Some(540)));
        assert_eq!(p(&["--lines", "100"]).unwrap().lines, Some(Some(360)));
        assert_eq!(p(&["--lines", "native"]).unwrap().lines, Some(None));
        assert!(USAGE.contains("\n  --lines <n> ") && USAGE.contains("[--lines <n>]"));
        let o = p(&["--race-select", "--class-select", "--saves"]).unwrap();
        assert!(o.race_select && o.class_select && o.saves);
        let o = p(&[]).unwrap();
        assert!(!o.race_select && !o.class_select && !o.saves);
        assert!(p(&["--leaderboard"]).unwrap().leaderboard && !o.leaderboard);
        assert!(p(&["--daily"]).unwrap().daily && !o.daily);
        for flag in [
            "--race-select",
            "--class-select",
            "--saves",
            "--leaderboard",
            "--daily",
        ] {
            assert!(USAGE.contains(&format!("\n  {flag} ")), "{flag}");
            assert!(USAGE.contains(&format!("[{flag}]")), "{flag}");
        }
        use crate::update::Word;
        assert_eq!(p(&[]).unwrap().update, None);
        for (which, word) in [
            ("out", Word::Out("0.6.0".into())),
            ("getting", Word::Getting("0.6.0".into(), 42)),
            (
                "failed",
                Word::Failed("0.6.0".into(), "the download failed".into()),
            ),
        ] {
            assert_eq!(p(&["--update", which]).unwrap().update, Some(word));
        }
        assert!(p(&["--update"]).is_err() && p(&["--update", "later"]).is_err());
        assert!(USAGE.contains("\n  --update <which> "));
        assert!(USAGE.contains("[--update <out|getting|failed>]"));
        assert_eq!((o.name, o.race), (None, None));
        for race in Race::ALL {
            let key = race.def().key;
            assert_eq!(p(&["--race", key]).unwrap().race, Some(race));
            assert!(USAGE.contains(key), "{key}");
        }
        assert_eq!(p(&["--race", "Orc"]).unwrap().race, Some(Race::Orc));
        assert!(p(&["--race"]).is_err() && p(&["--race", "troll"]).is_err());
        assert!(USAGE.contains("\n  --race <name> ") && USAGE.contains("[--race <name>]"));
        let named = |name| p(&["--name", name]).map(|o| o.name.unwrap());
        assert_eq!(named(" Old Yorick ").unwrap(), "Old Yorick");
        for bad in ["", "  ", "Zo\u{eb}", "Seventeen letters"] {
            assert!(named(bad).is_err(), "{bad:?}");
        }
        assert!(p(&["--name"]).is_err());
        assert!(USAGE.contains("\n  --name <name> ") && USAGE.contains("[--name <name>]"));
        assert!(USAGE.contains(&format!("up to {} letters", race_ui::NAME_MAX)));
        let o = p(&["--trait", "big-game-hunter", "--trait-count", "40"]).unwrap();
        assert_eq!(o.run_trait.as_deref(), Some("big-game-hunter"));
        assert_eq!(o.trait_count, Some(40));
        let o = p(&[]).unwrap();
        assert!(o.run_trait.is_none() && o.trait_count.is_none());
        assert!(p(&["--trait"]).is_err() && p(&["--trait-count", "many"]).is_err());
        assert!(USAGE.contains("\n  --trait <name> ") && USAGE.contains("[--trait <name>]"));
        assert!(USAGE.contains("\n  --trait-count <n> ") && USAGE.contains("[--trait-count <n>]"));
        let o = p(&["--specialty", "wand"]).unwrap();
        assert_eq!(o.specialty.as_deref(), Some("wand"));
        assert!(p(&["--specialty"]).is_err() && p(&[]).unwrap().specialty.is_none());
        assert!(USAGE.contains("\n  --specialty <weapon> "));
        assert!(USAGE.contains("[--specialty <weapon>]"));
        let o = p(&["--no-permadeath", "--dead"]).unwrap();
        assert!(o.no_permadeath && o.dead);
        let o = p(&["--dead"]).unwrap();
        assert!(!o.no_permadeath && o.dead, "each is asked for alone");
        let o = p(&[]).unwrap();
        assert!(!o.no_permadeath && !o.dead);
        for flag in ["--no-permadeath", "--dead"] {
            assert!(p(&[flag, "2"]).is_err(), "{flag} takes no value");
            assert!(USAGE.contains(&format!("\n  {flag} ")), "{flag}");
            assert!(USAGE.contains(&format!("[{flag}]")), "{flag}");
        }
        assert!(p(&["--permadeath"]).is_err(), "it is so unless told");
        assert!(p(&["--spring"]).unwrap().spring && !p(&[]).unwrap().spring);
        assert!(USAGE.contains("\n  --spring ") && USAGE.contains("[--spring]"));
        for kind in crate::traps::TrapKind::ALL {
            let o = p(&["--spring", "--trap", kind.name()]).unwrap();
            assert_eq!((o.spring, o.trap), (true, Some(kind)));
        }
        assert!(p(&["--trap"]).is_err() && p(&["--trap", "pit"]).is_err());
        assert!(USAGE.contains("\n  --trap <kind> ") && p(&[]).unwrap().trap.is_none());
        assert!(p(&["--altar"]).unwrap().altar && !p(&[]).unwrap().altar);
        assert!(USAGE.contains("\n  --altar ") && USAGE.contains("[--altar]"));
        use crate::items::LightSource;
        assert_eq!(p(&[]).unwrap().light, None);
        assert_eq!(
            p(&["--light", "torch"]).unwrap().light,
            Some(LightSource::Torch)
        );
        assert_eq!(
            p(&["--light", "lantern"]).unwrap().light,
            Some(LightSource::Lantern)
        );
        assert!(p(&["--light"]).is_err() && p(&["--light", "candle"]).is_err());
        assert!(USAGE.contains("\n  --light <which> "));
        assert!(USAGE.contains("[--light <torch|lantern>]"));
        assert_eq!(
            p(&["--sounds", "out/sfx"]).unwrap().sounds,
            Some(PathBuf::from("out/sfx"))
        );
        assert_eq!(p(&[]).unwrap().sounds, None);
        assert!(USAGE.contains("\n  --sounds <dir> "));
        assert!(USAGE.contains("[--sounds <dir>]"));
        let o = p(&[
            "--zoom",
            "2",
            "--aim",
            "0.9",
            "--textures",
            "t.png",
            "--layer",
            "wall",
        ])
        .unwrap();
        assert_eq!((o.zoom, o.aim), (Some(2.0), Some(0.9)));
        assert_eq!(o.textures, Some(PathBuf::from("t.png")));
        assert_eq!(o.layer.as_deref(), Some("wall"));
        assert_eq!(
            p(&["--wield", "bow"]).unwrap().wield.as_deref(),
            Some("bow")
        );
        assert!(USAGE.contains("\n  --wield <weapon> ") && USAGE.contains("[--wield <weapon>]"));
        for flag in [
            "--zoom <k>",
            "--aim <0..1>",
            "--textures <path>",
            "--layer <name>",
        ] {
            assert!(USAGE.contains(&format!("\n  {flag} ")), "{flag}");
        }
    }

    #[test]
    fn errors() {
        assert!(p(&["--seed"]).is_err());
        assert!(p(&["--seed", "-1"]).is_err());
        assert!(p(&["--depth", "0"]).is_err());
        assert!(p(&["--depth", "two"]).is_err());
        assert!(p(&["--pos", "1"]).is_err());
        assert!(p(&["--yaw", "NaN"]).is_err());
        assert!(p(&["--bogus"]).is_err());
        assert!(p(&["--sounds"]).is_err());
        assert!(p(&["--zoom", "0"]).is_err());
        assert!(p(&["--zoom", "-2"]).is_err());
        assert!(p(&["--textures"]).is_err());
        assert!(p(&["--wield"]).is_err());
        assert!(p(&["--xp"]).is_err());
        assert!(p(&["--xp", "-5"]).is_err());
        assert!(p(&["--xp", "lots"]).is_err());
        assert!(p(&["--coins"]).is_err());
        assert!(p(&["--coins", "-5"]).is_err());
        assert!(p(&["--lines"]).is_err());
        assert!(p(&["--use-skill"]).is_err());
        assert!(p(&["--use-skill", "c"]).is_err());
        assert!(p(&["--use-skill", "zx"]).is_err());
        assert!(p(&["--use-skill", "1"]).is_err());
        assert!(p(&["--lines", "chunky"]).is_err());
        assert!(p(&["--lines", "NaN"]).is_err());
    }
}
