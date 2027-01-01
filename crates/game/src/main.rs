//! The game: walk a generated dungeon floor in first person.
//!
//! `game --screenshot out.png` renders one frame offscreen and exits, so the
//! look can be checked without a window or a person at the keyboard.

// Built for release, the game is a program with a window and no console of
// its own: started from its icon, no black box opens beside it. Started
// from a terminal it still writes there (see `rejoin_console`). A debug
// build keeps its console, where a panic can be read.
#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

mod actors;
mod allies;
mod altar_ui;
mod altars;
mod anim;
mod barter;
mod bestiary;
mod black_market;
mod breath;
mod burrow;
mod character_ui;
mod class_ui;
mod classes;
mod cli;
mod collision;
mod combat;
mod daily;
mod decor;
mod derived;
mod doll;
mod doors;
#[cfg(test)]
mod drawn;
mod enchants;
mod etching;
mod explored;
mod fire;
mod flintlock;
mod floor_mesh;
mod forms;
mod frost;
mod gear;
#[cfg(test)]
mod gear_bench;
mod gobs;
mod grid;
mod ground;
mod growth;
mod hook;
mod hud;
mod icon_sheet;
mod interact;
mod inventory_icons;
mod inventory_ui;
mod item_facts;
mod items;
mod loot;
mod map_ui;
mod mastery;
mod menu;
mod models;
mod modifiers;
mod moves;
mod particles;
mod pixel_art;
mod player;
mod poison;
mod potions;
mod presence;
mod preview;
mod purse;
mod race_ui;
mod races;
mod relics;
mod relief;
mod rest;
mod revive;
mod rng;
mod rock;
mod run;
mod runs_ui;
mod save;
mod saves_ui;
mod settings;
mod settings_ui;
mod sheet;
mod shop;
mod shop_ui;
mod sigils;
mod skills;
mod smoke;
#[cfg(test)]
mod soak;
#[cfg(test)]
mod soak_goods;
mod sound;
mod stealth;
mod strata;
mod tabs;
mod textures;
mod torches;
mod touch;
mod town;
mod town_art;
mod town_mesh;
mod trainer_ui;
mod training;
mod traits;
mod trap_fire;
mod traps;
mod trim;
mod trophies;
mod update;
mod update_ui;
mod valuables;
mod waystone;
mod weapons;
mod world;

use std::process::ExitCode;

use anyhow::{Context, Result};
use engine::{
    AppConfig, Gpu, Renderer,
    glam::{Vec2, Vec3},
    offscreen,
};

use crate::{cli::Options, grid::TileGrid, player::Player, run::Run, world::World};

const SCREENSHOT_SIZE: (u32, u32) = (1280, 720);
/// Pixels across the window's icon, which the system halves cleanly for a
/// title bar and a taskbar.
const WINDOW_ICON: u32 = 64;

/// Gives a release build back the terminal it was started from, if it was
/// started from one: a program without a console of its own (see the top of
/// this file) has nowhere to write unless it joins its parent's. So
/// `--help`, `--map` and what the picture modes report are still read where
/// they were asked for. Started from its icon there is nothing to join, and
/// nothing happens; output sent to a file or a pipe goes there as ever.
/// Whether there is a terminal to be read in.
#[cfg(all(windows, not(debug_assertions)))]
fn rejoin_console() -> bool {
    #[link(name = "kernel32")]
    unsafe extern "system" {
        safe fn AttachConsole(process: u32) -> i32;
    }
    /// Stands for the process that started this one.
    const PARENT: u32 = u32::MAX;
    AttachConsole(PARENT) != 0
}

/// A debug build, or one for another system, has its console already.
#[cfg(not(all(windows, not(debug_assertions))))]
fn rejoin_console() -> bool {
    true
}

/// Puts `text` up in a box of the system's own and waits for it to be read:
/// for a player with no terminal, to whom the game would only be gone.
#[cfg(windows)]
fn show_box(text: &str) {
    use std::ffi::c_void;
    #[link(name = "user32")]
    unsafe extern "system" {
        fn MessageBoxW(window: *mut c_void, text: *const u16, title: *const u16, kind: u32) -> i32;
    }
    /// The icon of an error, and in front of the other windows.
    const ERROR_IN_FRONT: u32 = 0x10 | 0x1_0000;
    let wide = |s: &str| s.encode_utf16().chain([0]).collect::<Vec<u16>>();
    let (text, title) = (wide(text), wide("Soulink"));
    // SAFETY: both are strings that end in a zero and outlive the call, and
    // the box needs no window to belong to.
    unsafe {
        MessageBoxW(
            std::ptr::null_mut(),
            text.as_ptr(),
            title.as_ptr(),
            ERROR_IN_FRONT,
        )
    };
}

/// Another system always has somewhere to write (see [`rejoin_console`]).
#[cfg(not(windows))]
fn show_box(_: &str) {}

/// Runs the windowed game, and if it ends in an error or a panic gives
/// `tell` what it was, in words for the player.
fn or_tell(game: impl FnOnce() -> Result<()>, tell: impl FnOnce(&str)) -> Result<()> {
    use std::panic::{AssertUnwindSafe, catch_unwind, resume_unwind};
    // Nothing the game holds is looked at again after a panic.
    let ran = catch_unwind(AssertUnwindSafe(game));
    let why = match &ran {
        Ok(Ok(())) => return Ok(()),
        Ok(Err(e)) => format!("{e:#}"),
        Err(panic) => panic
            .downcast_ref::<String>()
            .cloned()
            .or_else(|| panic.downcast_ref::<&str>().map(|s| s.to_string()))
            .unwrap_or_default(),
    };
    tell(&format!("The game had to stop.\n\n{why}"));
    ran.unwrap_or_else(|panic| resume_unwind(panic))
}

fn main() -> ExitCode {
    let terminal = rejoin_console();
    let opts = match cli::parse(std::env::args().skip(1)) {
        Ok(o) => o,
        Err(e) => {
            eprintln!("error: {e:#}\n\n{}", cli::USAGE);
            return ExitCode::from(2);
        }
    };
    if opts.help {
        println!("{}", cli::USAGE);
        return ExitCode::SUCCESS;
    }
    match run(&opts, terminal) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("error: {e:#}");
            ExitCode::FAILURE
        }
    }
}

/// Does what `opts` ask. `terminal` is whether what is written to one is
/// seen.
fn run(opts: &Options, terminal: bool) -> Result<()> {
    if let Some(dir) = &opts.sounds {
        let lines =
            sound::audition(dir).with_context(|| format!("writing sounds to {}", dir.display()))?;
        for line in lines {
            println!("{line}");
        }
        println!("wrote every sound to {}", dir.display());
        return Ok(());
    }
    if let Some(path) = &opts.wares {
        const COLUMNS: u32 = 10;
        let (image, names) = icon_sheet::contact_sheet(COLUMNS, opts.model.as_deref());
        image
            .save_png(path)
            .with_context(|| format!("saving {}", path.display()))?;
        for (row, names) in names.chunks(COLUMNS as usize).enumerate() {
            println!("row {}: {}", row + 1, names.join(", "));
        }
        return Ok(());
    }
    if let Some(path) = &opts.textures {
        let image = match &opts.layer {
            None => textures::sheet(6),
            Some(name) => {
                let names = textures::layer::NAMES;
                let index = names.iter().position(|n| n == name).with_context(|| {
                    format!(
                        "--layer: unknown layer {name:?} (one of: {})",
                        names.join(", ")
                    )
                })?;
                textures::tiled(index as u32, 2)
            }
        };
        image
            .save_png(path)
            .with_context(|| format!("saving {}", path.display()))?;
        println!(
            "wrote {} ({}x{})",
            path.display(),
            image.width,
            image.height
        );
        return Ok(());
    }
    if let Some(name) = &opts.model {
        return model_screenshot(name, opts);
    }
    let run_trait = match opts.run_trait.as_deref() {
        None => None,
        Some(name) => Some(traits::Trait::from_name(name).with_context(|| {
            let keys = traits::Trait::ALL.map(|t| t.def().key);
            format!("--trait: {name:?} is not {}", cli::one_of(&keys))
        })?),
    };
    let class = match opts.class.as_deref() {
        // The class whose trait was asked for, if one was, or the one that
        // specialises.
        None if opts.specialty.is_some() && run_trait.is_none() => items::Class::Apprentice,
        None => run_trait.map_or(items::Class::Barbarian, traits::Trait::class),
        Some(name) => items::Class::ALL
            .into_iter()
            .find(|c| c.name().eq_ignore_ascii_case(name))
            .with_context(|| {
                let keys = items::Class::ALL.map(|c| c.def().key);
                format!("--class: {name:?} is not {}", cli::one_of(&keys))
            })?,
    };
    if let Some(t) = run_trait
        && t.class() != class
    {
        anyhow::bail!(
            "--trait: {} is a {}'s trait, not a {}'s",
            t.name(),
            t.class().name(),
            class.name()
        );
    }
    let specialty = match opts.specialty.as_deref() {
        None => None,
        Some(name) => {
            let may = traits::specialties(class, run_trait);
            if may.is_empty() {
                anyhow::bail!("--specialty: a {} has none", class.name());
            }
            let kind = may.iter().copied().find(|k| k.def().save_key == name);
            Some(kind.with_context(|| {
                let keys: Vec<&str> = may.iter().map(|k| k.def().save_key).collect();
                format!("--specialty: {name:?} is not {}", cli::one_of(&keys))
            })?)
        }
    };
    // The seed asked for; else 1 for a picture or a printed map, so they
    // come out the same every time; else a new one, so no two games are
    // the same dungeon.
    let seed = match opts.seed {
        Some(seed) => seed,
        None if opts.screenshot.is_some() || opts.map => 1,
        None => rng::fresh_seed(),
    };
    // A game starts in the town, as a run does. Asking for a floor, or for
    // a picture or a print of one, starts in the dungeon instead; asking
    // for the town, or for one of its screens, starts there whatever else.
    let headless = opts.screenshot.is_some() || opts.map;
    let in_town = opts.town
        || opts.shop
        || opts.trainer
        || opts.jeweller
        || opts.race_select
        || opts.class_select
        || opts.saves
        || opts.leaderboard
        || (!headless && opts.depth.is_none() && opts.pos.is_none());
    // Everything from here on but a printed map is drawn, and painting
    // what it is drawn with is the longest part of starting: it is set
    // going now, beside the making of the world and the opening of the
    // window.
    if !opts.map {
        // It takes every core for seconds, and at the usual priority the
        // whole machine stutters with it, other programs' sound and all.
        // The engine takes it back as the window is shown.
        engine::pacing::give_way(true);
        textures::begin();
    }
    let mut world = if in_town {
        // Its portal leads to the floor asked for, or to the first.
        let leads_to = opts.depth.unwrap_or(1);
        let run = Run::at_depth(seed, leads_to - 1);
        let mut world = World::with_specialty(run, class, run_trait, specialty);
        world.enter_town(leads_to);
        world
    } else {
        World::with_specialty(
            Run::at_depth(seed, opts.depth.unwrap_or(1)),
            class,
            run_trait,
            specialty,
        )
    };
    // Set here, before anything is made of the world, so it holds for
    // whatever that is: a run that is kept, a picture or a print.
    world.character.permadeath = !opts.no_permadeath;
    let (name, race) = (
        opts.name.as_deref().unwrap_or_default(),
        opts.race.unwrap_or_default(),
    );
    world.be(name, race);
    if let Some(count) = opts.trait_count {
        // Counted already: each trait takes what is its own, within its most.
        let state = &mut world.character.trait_state;
        state.rage = (count as f32).min(traits::RAGE_MAX);
        state.stacks = count.min(traits::STACK_MAX);
        state.surges = count.min(traits::SURGE_CAP);
        state.floors = count.min(traits::IRON_CAP);
        world.apply_gear();
        world.combat.fighter.health = world.combat.fighter.max_health;
        world.combat.fighter.mana = world.combat.fighter.max_mana;
        world.character.health = world.character.max_health();
        world.character.mana = world.character.max_mana();
    }
    if let Some(source) = opts.light {
        world.give_light(source);
    }
    if opts.reveal {
        for (x, y) in world.floor.secret_doors() {
            world.floor.reveal_secret_door(x, y);
        }
    }
    if opts.open_doors {
        world.open_every_door();
    }
    if opts.map {
        print!(
            "{}",
            decor::map_text(&world.floor, &world.combat.props, &world.combat.altars)
        );
        if world.town.is_some() {
            println!("the town");
        } else {
            println!(
                "seed {}, layer {}, floor {} of {}",
                world.run.seed,
                world.run.layer(),
                world.run.floor_in_layer(),
                run::FLOORS_PER_LAYER
            );
        }
        return Ok(());
    }
    world.player = start_player(&world.floor, world.player, opts)?;
    world.look_around();
    if opts.loot {
        world.loot_everything();
    }
    if opts.altar && !world.stand_altar() {
        anyhow::bail!("--altar: there is no room for one before the player, or this is the town");
    }
    if opts.waystone {
        world.give_waystone();
        if opts.screenshot.is_some() {
            world.picture_waystone();
        }
    }
    if opts.valuables {
        let depth = world.run.depth.max(1);
        let class = world.character.class;
        for item in loot::valuables_kit(class, depth, world.run.seed, &mut world.ids) {
            let _ = world.character.inventory.add(item);
        }
    }
    if opts.enchanted {
        // Whatever each piece takes the place of goes into the pack.
        let depth = world.run.depth.max(1);
        let who = classes::Wearer::of(&world.character);
        for item in loot::enchanted_kit(who, depth, world.run.seed, &mut world.ids) {
            let inventory = &mut world.character.inventory;
            if let Ok(at) = inventory.add(item) {
                let _ = inventory.equip(at);
            }
        }
        world.apply_gear();
    }
    if let Some(form) = opts.hold {
        let depth = world.run.depth.max(1);
        let class = world.character.class;
        let rarity = opts.rarity.unwrap_or(crate::items::Rarity::Common);
        let seed = world.run.seed;
        let item = loot::held_weapon(form, rarity, class, depth, seed, &mut world.ids);
        let inventory = &mut world.character.inventory;
        if let Ok(at) = inventory.add(item) {
            let _ = inventory.equip(at);
        }
        world.apply_gear();
    }
    if let Some(relic) = opts.relic {
        world.give_relic(relic);
    }
    // Using a skill needs it trained.
    if opts.skills || opts.use_skill.is_some() {
        world.give_skills();
    }
    if let Some(side) = opts.perks {
        world.give_perks(side);
    }
    if let Some(xp) = opts.xp {
        world.gain_xp(xp);
    }
    // With everything the attributes come from in place.
    if let Some(kind) = opts.rested {
        world.take_rest(kind);
        world.character.health = world.combat.fighter.health.ceil() as u32;
        world.character.mana = world.combat.fighter.mana as u32;
    }
    if let Some(coins) = opts.coins {
        world.character.currency = coins;
    }
    if opts.explored {
        world.explore_everything();
    }
    if let Some(path) = &opts.moves {
        return moves_sheet(&world, path);
    }
    match &opts.screenshot {
        Some(path) => {
            let gpu = Gpu::new(Gpu::new_instance(), None)?;
            let mut renderer = Renderer::new(&gpu, offscreen::OFFSCREEN_FORMAT);
            // The world in as many lines as asked for; the run's own setting
            // otherwise, which headless is always the default, native.
            if let Some(lines) = opts.lines {
                world.prefs.values.screen_lines = lines;
            }
            renderer.set_screen_lines(engine::Game::screen_lines(&world));
            world.upload(&gpu, &mut renderer);
            let mut frame = world.frame_params(1.0);
            let (w, h) = SCREENSHOT_SIZE;
            if let Some(p) = opts.swing {
                // Without --model, --pose may name an active skill ("whirl",
                // "war cry", "piercing shot"): the swing pictured is then
                // that skill's motion, at its own times.
                if let Some(name) = opts.pose.as_deref() {
                    let skill = skills::Skill::ALL
                        .into_iter()
                        .find(|s| {
                            s.def()
                                .name
                                .eq_ignore_ascii_case(&name.replace(['_', '-'], " "))
                        })
                        .with_context(|| format!("--pose: {name:?} is not an active skill"))?;
                    world.combat.fighter.acting = Some(skill);
                }
                let (windup, recover) = world.combat.fighter.swing_times();
                let t = p.clamp(0.0, 1.0) * (windup + recover);
                world.combat.fighter.swing = if t < windup {
                    combat::Swing::WindingUp { t }
                } else {
                    combat::Swing::Recovering { t: t - windup }
                };
            }
            if let Some(names) = opts.meet.as_deref() {
                world.meet(names)?;
            }
            if opts.spring && !world.picture_trap(opts.trap) {
                anyhow::bail!("--spring: there is no trap here, nor room to lay one");
            }
            if let Some(kind) = opts.resting {
                // The key goes down once and is held, as a player holds it.
                if let Some(why) = world.rest_refused(kind) {
                    anyhow::bail!("--resting: {why}");
                }
                let half_way = rest::HOLD_TIME + kind.def().takes / 2.0;
                let mut input = engine::InputState::default();
                input.key(kind.def().key, true);
                let dt = 1.0 / 60.0;
                let seconds = opts.wait.unwrap_or(half_way);
                for _ in 0..(seconds.clamp(0.0, 60.0) / dt).round() as u32 {
                    world.tick(&input, dt);
                    input.end_tick();
                }
                world.sync_floor(&gpu, &mut renderer);
            } else if let Some(seconds) = opts.wait {
                // Nothing pressed: what was met does as it will.
                let input = engine::InputState::default();
                let dt = 1.0 / 60.0;
                for _ in 0..(seconds.clamp(0.0, 60.0) / dt).round() as u32 {
                    world.tick(&input, dt);
                }
                world.sync_floor(&gpu, &mut renderer);
            }
            if let Some(slot) = opts.use_skill {
                // Press the skill's key once, then let the game run on: for
                // the --attack seconds if given, no attack made, else half a
                // second.
                let mut input = engine::InputState::default();
                let key = world::SKILL_KEYS[slot];
                let dt = 1.0 / 60.0;
                let seconds = opts.attack.unwrap_or(0.5);
                for i in 0..(seconds.clamp(0.0, 60.0) / dt).round().max(1.0) as u32 {
                    input.key(key, i == 0);
                    world.tick(&input, dt);
                    input.end_tick();
                }
                world.sync_floor(&gpu, &mut renderer);
            } else if let Some(seconds) = opts.attack {
                // Click attack over and over: light swings, chained, or
                // shot after shot.
                let mut input = engine::InputState::default();
                let key = world::ATTACK_KEYS[0];
                let dt = 1.0 / 60.0;
                for i in 0..(seconds.clamp(0.0, 60.0) / dt).round() as u32 {
                    input.key(key, i % 2 == 0);
                    world.tick(&input, dt);
                    input.end_tick();
                }
                world.sync_floor(&gpu, &mut renderer);
            }
            if opts.dead {
                // Slain where they stand, unless what went before has done
                // it, and then the pause before a key is taken runs out. The
                // fight tells only of a blow of its own that kills, so the
                // death is told here.
                if !matches!(world.phase, world::Phase::Dead { .. }) {
                    world.combat.fighter.health = 0.0;
                    world.die();
                }
                let input = engine::InputState::default();
                let dt = 1.0 / 60.0;
                for _ in 0..((world::DEATH_PAUSE + 0.1) / dt).round() as u32 {
                    world.tick(&input, dt);
                }
                world.sync_floor(&gpu, &mut renderer);
            }
            // What was done may have moved the player (a Blink does): the
            // picture is taken from where they stand now.
            if opts.use_skill.is_some()
                || opts.attack.is_some()
                || opts.wait.is_some()
                || opts.resting.is_some()
                || opts.dead
            {
                frame = world.frame_params(1.0);
            }
            if let Some(seconds) = opts.clock {
                world.time = seconds.max(0.0);
            }
            // One screen at a time, as in play.
            world.character_open = opts.character;
            if let Some(page) = opts.page {
                world.character_screen.turn_to(page);
            }
            world.inventory_open = opts.inventory && !opts.character;
            if opts.map_side {
                world.map_up = map_ui::MapUp::Side;
            }
            if opts.map_screen {
                world.open_full_map();
            }
            if let Some(bargain) = opts.bargain
                && !world.picture_bargain(bargain)
            {
                anyhow::bail!(
                    "--bargain: no altar here offers that to this character, or there is no room for one"
                );
            }
            if opts.settings {
                world.open_pause();
            }
            let mut scene = engine::Scene::new();
            world.draw_scene(&mut scene, 1.0);
            let mut ui = engine::Ui::new(w, h);
            if opts.shop {
                world.dealing = Some(town::Role::Merchant);
            } else if opts.trainer {
                training::refresh(&mut world.character);
                world.dealing = Some(town::Role::Trainer);
            } else if opts.jeweller {
                world.dealing = Some(town::Role::Jeweller);
            }
            // The screens before a run have the picture to themselves: no
            // HUD under them.
            if opts.race_select {
                let mut screen = race_ui::RaceScreen::new();
                screen.fill(name, race);
                screen.draw(&mut ui);
                menu::draw_line(
                    &mut ui,
                    menu::Menu::Races,
                    inventory_ui::DIM_TEXT,
                    menu::VERSION,
                );
            } else if opts.class_select {
                let info = class_ui::ClassInfo {
                    carried: opts.coins.unwrap_or(0),
                    race,
                };
                let mut screen = class_ui::ClassScreen::new();
                screen.set_permadeath(!opts.no_permadeath);
                screen.daily = opts.daily.then_some(20_819);
                screen.select(class);
                screen.select_trait(class, run_trait);
                if let Some(weapon) = specialty {
                    screen.select_specialty(class, weapon);
                }
                debug_assert_eq!(screen.selected(), class);
                debug_assert_eq!(screen.run_trait(class), run_trait);
                let _ = screen.update(&engine::InputState::default());
                screen.draw(&mut ui, &info);
                if let Some(day) = screen.daily {
                    menu::draw_day(&mut ui, menu::Menu::Classes, day);
                }
                menu::draw_line(
                    &mut ui,
                    menu::Menu::Classes,
                    inventory_ui::DIM_TEXT,
                    menu::VERSION,
                );
            } else if opts.saves {
                let saves = save::samples();
                let mut screen = saves_ui::SavesScreen::new();
                let _ = screen.update(&saves, &engine::InputState::default(), 0.0);
                screen.draw(&mut ui, &saves, save::SAMPLE_NOW);
                menu::draw_line(
                    &mut ui,
                    menu::Menu::Characters,
                    inventory_ui::DIM_TEXT,
                    menu::VERSION,
                );
                if opts.settings {
                    world.pause.show_settings();
                    world.pause.draw(&mut ui, &world.prefs.values);
                }
            } else if opts.leaderboard {
                let runs = [save::daily_samples(), save::past_samples()].concat();
                let mut screen = runs_ui::RunsScreen::new();
                screen.turn_to(opts.daily);
                screen.draw(&mut ui, &runs, save::SAMPLE_NOW);
                menu::draw_line(
                    &mut ui,
                    menu::Menu::Leaderboard,
                    inventory_ui::DIM_TEXT,
                    menu::VERSION,
                );
            } else {
                world.draw_ui(&mut ui);
            }
            if let Some(word) = &opts.update
                && (opts.race_select || opts.class_select || opts.saves || opts.leaderboard)
            {
                update_ui::UpdateCard::default().draw(&mut ui, word);
            }
            let image =
                offscreen::render_to_image_scene(&gpu, &mut renderer, w, h, &frame, &scene, &ui)?;
            image
                .save_png(path)
                .with_context(|| format!("saving {}", path.display()))?;
            println!("wrote {} ({w}x{h}, {})", path.display(), gpu.backend_name());
            Ok(())
        }
        None => {
            // Only a real game reads and writes the player's settings; the
            // headless modes keep to the defaults.
            world.prefs = settings::Prefs::user();
            world.sfx = sound::Sfx::open();
            world.sfx.set_volume(world.prefs.values.volume_gain());
            world.sfx.set_music(world.prefs.values.music_gain());
            // And only a real game tells Discord. It is opened whatever the
            // setting says, so that turning it on mid-game is heard; what is
            // told goes by it.
            let own_id = world.prefs.values.discord_app_id;
            world.discord = presence::Link::open(own_id.unwrap_or(presence::APP_ID));
            // Nor does anything else look for a newer release.
            world.session.updates = update::Updater::open(world.prefs.values.updates);
            // Nor does anything else read or write the player's saves.
            world.session.saves = save::Store::user();
            world.session.next_seed = seed;
            // Asking on the command line for someone to be, a place to start or
            // something to start with begins that run at once, as a new
            // character with a save of its own. Otherwise the game opens
            // on its screens: the saved characters, or the races.
            let outright = opts.name.is_some()
                || opts.race.is_some()
                || opts.class.is_some()
                || opts.run_trait.is_some()
                || opts.specialty.is_some()
                || opts.no_permadeath
                || opts.depth.is_some()
                || opts.pos.is_some()
                || opts.town
                || opts.loot
                || opts.waystone
                || opts.altar
                || opts.light.is_some()
                || opts.enchanted
                || opts.hold.is_some()
                || opts.relic.is_some()
                || opts.valuables
                || opts.xp.is_some()
                || opts.skills
                || opts.perks.is_some()
                || opts.use_skill.is_some()
                || opts.meet.is_some()
                || opts.rested.is_some()
                || opts.coins.is_some()
                || opts.explored
                || opts.reveal
                || opts.open_doors;
            if outright {
                // This run has taken the seed; the next takes another.
                world.session.next_seed = menu::seed_after(seed);
                world.adopt();
            } else {
                world.open_front();
            }
            let config = AppConfig {
                icon: Some(sigils::window_icon(WINDOW_ICON)),
                ..AppConfig::default()
            };
            or_tell(
                || {
                    engine::run(config, world)?;
                    update::restart_if_updated()
                },
                |why| {
                    if !terminal {
                        show_box(why);
                    }
                },
            )
        }
    }
}

/// Renders one model on a bare stage to the screenshot path.
fn model_screenshot(name: &str, opts: &Options) -> Result<()> {
    // "skeleton-elite" pictures the elite version of the skeleton.
    let (base, elite) = match name.strip_suffix("-elite") {
        Some(base) => (base, true),
        None => (name, false),
    };
    let model = models::Model::from_name(base).with_context(|| {
        let names: Vec<_> = models::Model::every().iter().map(|m| m.name()).collect();
        format!(
            "--model: unknown model {name:?} (one of: {}, or a creature's name with -elite)",
            names.join(", ")
        )
    })?;
    let path = opts
        .screenshot
        .as_ref()
        .context("--model needs --screenshot <file.png>")?;
    let wield = match &opts.wield {
        None => None,
        Some(name) => Some(
            items::WeaponKind::ALL
                .into_iter()
                .find(|&w| actors::held_model(w).name() == name)
                .filter(|&w| anim::kind_of(model).is_some_and(|kind| anim::held(kind, w).is_some()))
                .with_context(|| {
                    format!(
                        "--wield: {name:?} is not a weapon {} can carry (the skeleton \
                         carries a sword, axe, mace, greataxe, warhammer, quarterstaff, \
                         spear, bow, crossbow, staff or wand)",
                        model.name()
                    )
                })?,
        ),
    };
    // A weapon is put in the hand by a pose: standing, unless told.
    let pose_name = opts.pose.as_deref().or(wield.map(|_| "stand"));
    let pose = match pose_name {
        None => None,
        Some(pose) => Some(
            anim::kind_of(model)
                .and_then(|kind| anim::named(anim::Figure::armed(kind, wield), pose))
                .with_context(|| {
                    format!(
                        "--pose: {pose:?} is not a pose of {} (creatures only; one of: {})",
                        model.name(),
                        anim::POSE_NAMES.join(", ")
                    )
                })?,
        ),
    };
    let (mesh, mut frame) = preview::stage(
        model,
        elite,
        opts.yaw_degrees.unwrap_or(0.0),
        pose.as_ref(),
        wield,
    );
    let (w, h) = SCREENSHOT_SIZE;
    if let Some(zoom) = opts.zoom {
        let aim = opts.aim.unwrap_or(0.5);
        preview::move_in(&mesh, &mut frame.camera, w as f32 / h as f32, zoom, aim);
    }
    let gpu = Gpu::new(Gpu::new_instance(), None)?;
    let mut renderer = Renderer::new(&gpu, offscreen::OFFSCREEN_FORMAT);
    renderer.set_texture_layers(&gpu, &textures::all());
    renderer.set_sheen_layers(textures::layer::ONCE..textures::layer::COUNT);
    renderer.add_static_mesh(&gpu, &mesh);
    let image = offscreen::render_to_image(&gpu, &mut renderer, w, h, &frame)?;
    image
        .save_png(path)
        .with_context(|| format!("saving {}", path.display()))?;
    println!("wrote {} ({w}x{h}, {})", path.display(), model.name());
    Ok(())
}

/// Pictures everything the weapon in hand does, a row to each move and a
/// column to each moment of it, on a plain lit ground, and prints what the
/// rows are.
fn moves_sheet(world: &World, path: &std::path::Path) -> Result<()> {
    const CELL: (u32, u32) = (320, 180);
    let (form, rarity) = world.held_arm().context("--moves: nothing in hand")?;
    let rows = moves::showings(form.kind().def().view, &world.combat.fighter);
    let gpu = Gpu::new(Gpu::new_instance(), None)?;
    let mut renderer = Renderer::new(&gpu, offscreen::OFFSCREEN_FORMAT);
    renderer.set_texture_layers(&gpu, &textures::all_with_pictures());
    renderer.set_sheen_layers(textures::layer::ONCE..textures::layer::COUNT);
    let models = actors::ModelSet::upload(&gpu, &mut renderer);
    let (w, h) = CELL;
    // The preview's lights, with nothing standing in them but what is held.
    let (_, mut frame) = preview::stage(models::Model::Arm(form, rarity), false, 0.0, None, None);
    frame.lighting.fog_color = Vec3::splat(0.09);
    frame.lighting.ambient = Vec3::splat(0.75);
    let ui = engine::Ui::new(w, h);
    let mut sheet = engine::Image::new(
        w * moves::MOMENTS as u32,
        h * rows.len() as u32,
        [0, 0, 0, 255],
    );
    for (row, showing) in rows.into_iter().enumerate() {
        println!("row {}: {}", row + 1, showing.name);
        for (column, fighter) in showing.moments.into_iter().enumerate() {
            let mut scene = engine::Scene::new();
            actors::draw_held(
                &mut scene,
                &models,
                &fighter,
                Some((form, rarity)),
                // The sheet is of how the weapon moves: no shimmer on it.
                &actors::Charm::NONE,
                0.0,
                false,
            );
            let cell =
                offscreen::render_to_image_scene(&gpu, &mut renderer, w, h, &frame, &scene, &ui)?;
            // A dark line is left between one cell and the next.
            for y in 0..h - 1 {
                let to = ((row as u32 * h + y) * sheet.width + column as u32 * w) as usize;
                let from = (y * w) as usize;
                sheet.pixels[to..to + w as usize - 1]
                    .copy_from_slice(&cell.pixels[from..from + w as usize - 1]);
            }
        }
    }
    sheet
        .save_png(path)
        .with_context(|| format!("saving {}", path.display()))?;
    println!(
        "wrote {} ({}x{})",
        path.display(),
        sheet.width,
        sheet.height
    );
    Ok(())
}

/// Where the player starts: where the world has put them, unless the
/// options say otherwise.
fn start_player(floor: &dungeon::Floor, mut player: Player, opts: &Options) -> Result<Player> {
    if let Some((x, z)) = opts.pos {
        let (w, h) = (floor.width, floor.height);
        if !(0.0..w as f32).contains(&x) || !(0.0..h as f32).contains(&z) {
            anyhow::bail!("--pos: {x} {z} is off the floor, which is {w} by {h} tiles");
        }
        player = player.moved_to(Vec2::new(x, z), player.yaw);
        if floor.blocks(x.floor() as i32, z.floor() as i32) {
            eprintln!("warning: --pos {x} {z} is inside a wall");
        } else if collision::overlaps_wall(floor, player.pos, player::RADIUS) {
            eprintln!("warning: --pos {x} {z} is too close to a wall to stand at");
        }
    }
    if let Some(deg) = opts.yaw_degrees {
        player.yaw = deg.to_radians().rem_euclid(std::f32::consts::TAU);
    }
    Ok(player)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nobody_starts_off_the_floor() {
        let world = World::new(Run::at_depth(1, 1));
        let start = |x, z| {
            let opts = Options {
                pos: Some((x, z)),
                ..Options::default()
            };
            start_player(&world.floor, world.player, &opts)
        };
        let at = world.player.pos;
        assert_eq!(start(at.x, at.y).unwrap().pos, at);
        assert!(start(0.5, 0.5).is_ok(), "in a wall is only warned of");
        let (w, h) = (world.floor.width as f32, world.floor.height as f32);
        for (x, z) in [(-0.1, 2.0), (2.0, -5.0), (w, 2.0), (2.0, h), (1e30, 1e30)] {
            assert!(start(x, z).is_err(), "{x} {z}");
        }
    }

    #[test]
    fn a_game_that_has_to_stop_says_why() {
        let told = std::cell::RefCell::new(None);
        let tell = |why: &str| *told.borrow_mut() = Some(why.to_string());
        assert!(or_tell(|| Ok(()), tell).is_ok());
        assert_eq!(told.take(), None, "nothing went wrong");

        let error = || Err(anyhow::anyhow!("no card")).context("opening the window");
        assert!(or_tell(error, tell).is_err());
        let why = told.take().expect("told");
        assert!(why.ends_with("opening the window: no card"), "{why}");

        let panics = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            or_tell(|| panic!("a bug, {}", 7), tell)
        }));
        assert!(panics.is_err(), "it is a panic still");
        let why = told.take().expect("told");
        assert!(why.ends_with("a bug, 7"), "{why}");
    }
}
