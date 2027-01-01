//! The player's settings: the frame rate cap, how many lines of pixels the
//! world is drawn in, whether the game covers the whole screen or runs in a
//! window, mouse sensitivity, the sound volume, the music's own volume under
//! it, whether Discord is told what the player is doing (Rich Presence) and
//! whether the game looks for a newer release when it starts. Changed on the
//! pause screen ([`crate::settings_ui`]) and kept between runs in a small
//! text file of `key = value` lines:
//!
//! ```text
//! fps_cap = vsync
//! screen_lines = native
//! fullscreen = off
//! mouse_sensitivity = 1.00
//! volume = 100
//! music = 100
//! discord_presence = on
//! check_for_updates = on
//! ```
//!
//! `fullscreen`, `discord_presence` and `check_for_updates` are `on` or
//! `off` (read in any case, and `true`, `yes` and `1` or `false`, `no` and
//! `0` too). One more line may be added by hand, `discord_app_id = ` and the
//! number of a Discord application of the player's own, for the game to
//! appear in Discord under that in place of the one built in. It must be a
//! whole number above zero, or the line counts for nothing. It is set in the
//! file only, never on a screen, and written back only when there is one.
//!
//! The file lives beside the game's executable ([`default_path`]), with the
//! saves in a folder next to it. Reading it never fails: a
//! missing or unreadable file is the defaults, unknown keys are ignored, a
//! value out of range is clamped and one that makes no sense is the
//! default. Writing it never stops the game either; a failure is reported
//! on stderr and play goes on.

use std::{
    fs::File,
    io::{self, Write},
    path::{Path, PathBuf},
    sync::OnceLock,
};

use engine::FrameCap;

/// The frame rate choices, in the order the screen steps through them.
pub const FPS_CHOICES: [FrameCap; 9] = [
    FrameCap::Vsync,
    FrameCap::Fps(30),
    FrameCap::Fps(60),
    FrameCap::Fps(90),
    FrameCap::Fps(120),
    FrameCap::Fps(144),
    FrameCap::Fps(165),
    FrameCap::Fps(240),
    FrameCap::Unlimited,
];

/// How many lines of pixels the world can be drawn in, in the order the
/// screen steps through them: `None` is as many as the window has, and the
/// fewer there are the older the game looks. The HUD and the menus are
/// always drawn at the window's own size.
pub const SCREEN_LINES_CHOICES: [Option<u32>; 5] =
    [None, Some(720), Some(540), Some(480), Some(360)];

/// Mouse sensitivity, as a multiple of the game's own turn rate.
pub const SENSITIVITY_MIN: f32 = 0.2;
pub const SENSITIVITY_MAX: f32 = 3.0;
/// The steps it moves in.
pub const SENSITIVITY_STEP: f32 = 0.05;
/// The most the volume and the music go up to, in percent.
pub const VOLUME_MAX: u32 = 100;

const FILE_NAME: &str = "settings.cfg";
/// The folder the saves are in, beside the settings file.
pub const SAVES_FOLDER: &str = "saves";
/// Where in `%APPDATA%` both were kept before, the latest first: 0.4.0 and
/// older were called Dungeon Engine.
const OLD_FOLDERS: [&str; 2] = ["Soulink", "Dungeon Engine"];

const KEY_FPS: &str = "fps_cap";
const KEY_SCREEN_LINES: &str = "screen_lines";
const KEY_FULLSCREEN: &str = "fullscreen";
const KEY_SENSITIVITY: &str = "mouse_sensitivity";
const KEY_VOLUME: &str = "volume";
const KEY_MUSIC: &str = "music";
const KEY_DISCORD: &str = "discord_presence";
const KEY_UPDATES: &str = "check_for_updates";
const KEY_DISCORD_APP_ID: &str = "discord_app_id";

/// What the player has set.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Settings {
    /// How fast frames are drawn: always one of [`FPS_CHOICES`].
    pub fps: FrameCap,
    /// How many lines of pixels the world is drawn in, `None` for the
    /// window's own: always one of [`SCREEN_LINES_CHOICES`].
    pub screen_lines: Option<u32>,
    /// Whether the game covers the whole screen, with no frame round it,
    /// rather than running in a window.
    pub fullscreen: bool,
    /// Mouse look speed as a multiple of the default, [`SENSITIVITY_MIN`]
    /// to [`SENSITIVITY_MAX`] in [`SENSITIVITY_STEP`]s.
    pub sensitivity: f32,
    /// Master volume in percent, 0 to [`VOLUME_MAX`].
    pub volume: u32,
    /// The music's volume under the master's, in percent, 0 to
    /// [`VOLUME_MAX`].
    pub music: u32,
    /// Whether Discord is told what the player is doing (Rich Presence).
    pub discord: bool,
    /// Whether the game looks for a newer release when it starts.
    pub updates: bool,
    /// The Discord application id to appear under, in place of the one
    /// built into the game. Set in the settings file only.
    pub discord_app_id: Option<u64>,
}

impl Default for Settings {
    /// What the game did before it had settings: vsync, the world drawn at
    /// the window's own size, a window and not the whole screen, the turn
    /// rate it was tuned at, full volume.
    fn default() -> Self {
        Self {
            fps: FrameCap::Vsync,
            screen_lines: None,
            fullscreen: false,
            sensitivity: 1.0,
            volume: VOLUME_MAX,
            music: VOLUME_MAX,
            discord: true,
            updates: true,
            discord_app_id: None,
        }
    }
}

impl Settings {
    /// Where the frame cap stands in [`FPS_CHOICES`].
    pub fn fps_index(&self) -> usize {
        FPS_CHOICES.iter().position(|&c| c == self.fps).unwrap_or(0)
    }

    /// Moves the frame cap `by` places along [`FPS_CHOICES`], stopping at
    /// the ends, or going round if `wrap`. True if it changed.
    pub fn step_fps(&mut self, by: i32, wrap: bool) -> bool {
        let n = FPS_CHOICES.len() as i32;
        let i = self.fps_index() as i32 + by;
        let i = if wrap {
            i.rem_euclid(n)
        } else {
            i.clamp(0, n - 1)
        };
        let before = self.fps;
        self.fps = FPS_CHOICES[i as usize];
        self.fps != before
    }

    /// Where the screen lines stand in [`SCREEN_LINES_CHOICES`].
    pub fn screen_lines_index(&self) -> usize {
        SCREEN_LINES_CHOICES
            .iter()
            .position(|&c| c == self.screen_lines)
            .unwrap_or(0)
    }

    /// Moves the screen lines `by` places along [`SCREEN_LINES_CHOICES`],
    /// stopping at the ends, or going round if `wrap`. True if it changed.
    pub fn step_screen_lines(&mut self, by: i32, wrap: bool) -> bool {
        let n = SCREEN_LINES_CHOICES.len() as i32;
        let i = self.screen_lines_index() as i32 + by;
        let i = if wrap {
            i.rem_euclid(n)
        } else {
            i.clamp(0, n - 1)
        };
        let before = self.screen_lines;
        self.screen_lines = SCREEN_LINES_CHOICES[i as usize];
        self.screen_lines != before
    }

    /// Has the game cover the whole screen, or run in a window. True if it
    /// changed.
    pub fn set_fullscreen(&mut self, on: bool) -> bool {
        let before = self.fullscreen;
        self.fullscreen = on;
        self.fullscreen != before
    }

    /// Sets the sensitivity to the step nearest `x`, kept in range. True if
    /// it changed. Not-a-number leaves it alone.
    pub fn set_sensitivity(&mut self, x: f32) -> bool {
        if !x.is_finite() {
            return false;
        }
        let before = self.sensitivity;
        self.sensitivity = snap_sensitivity(x);
        self.sensitivity != before
    }

    /// Moves the sensitivity `steps` steps. True if it changed.
    pub fn step_sensitivity(&mut self, steps: i32) -> bool {
        self.set_sensitivity(self.sensitivity + steps as f32 * SENSITIVITY_STEP)
    }

    /// Sets the volume to `percent`, kept in range. True if it changed.
    pub fn set_volume(&mut self, percent: i64) -> bool {
        let before = self.volume;
        self.volume = percent.clamp(0, i64::from(VOLUME_MAX)) as u32;
        self.volume != before
    }

    /// Sets the music to `percent`, kept in range. True if it changed.
    pub fn set_music(&mut self, percent: i64) -> bool {
        let before = self.music;
        self.music = percent.clamp(0, i64::from(VOLUME_MAX)) as u32;
        self.music != before
    }

    /// Turns telling Discord what the player is doing on or off. True if it
    /// changed.
    pub fn set_discord(&mut self, on: bool) -> bool {
        let before = self.discord;
        self.discord = on;
        self.discord != before
    }

    /// Turns looking for a newer release when the game starts on or off.
    /// True if it changed.
    pub fn set_updates(&mut self, on: bool) -> bool {
        let before = self.updates;
        self.updates = on;
        self.updates != before
    }

    /// The master gain the volume gives (see [`volume_gain`]).
    pub fn volume_gain(&self) -> f32 {
        volume_gain(self.volume)
    }

    /// The gain of the music under the master's, by the same taper.
    pub fn music_gain(&self) -> f32 {
        volume_gain(self.music)
    }

    /// Reads settings from the text of a settings file. Anything missing or
    /// wrong is the default (see the module docs); this never fails.
    pub fn parse(text: &str) -> Self {
        let mut s = Self::default();
        for line in text.lines() {
            let line = line.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            let Some((key, value)) = line.split_once('=') else {
                continue;
            };
            let value = value.trim();
            match key.trim() {
                KEY_FPS => s.fps = parse_fps(value).unwrap_or(s.fps),
                KEY_SCREEN_LINES => {
                    s.screen_lines = parse_screen_lines(value).unwrap_or(s.screen_lines)
                }
                KEY_FULLSCREEN => s.fullscreen = parse_on_off(value).unwrap_or(s.fullscreen),
                KEY_SENSITIVITY => {
                    if let Ok(x) = value.parse::<f32>() {
                        s.set_sensitivity(x);
                    }
                }
                KEY_VOLUME => {
                    if let Some(x) = parse_percent(value) {
                        s.set_volume(x);
                    }
                }
                KEY_MUSIC => {
                    if let Some(x) = parse_percent(value) {
                        s.set_music(x);
                    }
                }
                KEY_DISCORD => s.discord = parse_on_off(value).unwrap_or(s.discord),
                KEY_UPDATES => s.updates = parse_on_off(value).unwrap_or(s.updates),
                KEY_DISCORD_APP_ID => s.discord_app_id = parse_app_id(value).or(s.discord_app_id),
                _ => {}
            }
        }
        s
    }

    /// The settings as the text of a settings file.
    pub fn to_text(self) -> String {
        let fps = match self.fps {
            FrameCap::Vsync => "vsync".to_string(),
            FrameCap::Unlimited => "unlimited".to_string(),
            FrameCap::Fps(n) => n.to_string(),
        };
        let lines = screen_lines_text(self.screen_lines);
        let fullscreen = on_off_text(self.fullscreen);
        let discord = on_off_text(self.discord);
        let updates = on_off_text(self.updates);
        let mut text = format!(
            "# Soulink settings. fps_cap is vsync, unlimited or a number\n\
             # of frames a second; screen_lines is native or how many lines of\n\
             # pixels to draw the world in (720, 540, 480 or 360);\n\
             # fullscreen is on or off, whether the game covers the whole\n\
             # screen or runs in a window;\n\
             # mouse_sensitivity is a multiple of the default\n\
             # ({SENSITIVITY_MIN:.1} to {SENSITIVITY_MAX:.1}); volume is a percentage;\n\
             # music is a percentage too, of the music alone, under volume;\n\
             # discord_presence is on or off, whether Discord shows what you\n\
             # are doing in the game. A line discord_app_id = a number may be\n\
             # added: the id of a Discord application of your own, to show\n\
             # under in place of the game's. Leave it out to use the game's.\n\
             # check_for_updates is on or off, whether the game looks for a\n\
             # newer release when it starts.\n\
             {KEY_FPS} = {fps}\n\
             {KEY_SCREEN_LINES} = {lines}\n\
             {KEY_FULLSCREEN} = {fullscreen}\n\
             {KEY_SENSITIVITY} = {:.2}\n\
             {KEY_VOLUME} = {}\n\
             {KEY_MUSIC} = {}\n\
             {KEY_DISCORD} = {discord}\n\
             {KEY_UPDATES} = {updates}\n",
            self.sensitivity, self.volume, self.music
        );
        if let Some(id) = self.discord_app_id {
            text.push_str(&format!("{KEY_DISCORD_APP_ID} = {id}\n"));
        }
        text
    }
}

/// `x` kept in range and on a step.
fn snap_sensitivity(x: f32) -> f32 {
    let x = x.clamp(SENSITIVITY_MIN, SENSITIVITY_MAX);
    // Round on whole hundredths so the steps come out exact in the file.
    let hundredths = (x / SENSITIVITY_STEP).round() * (SENSITIVITY_STEP * 100.0);
    (hundredths.round() / 100.0).clamp(SENSITIVITY_MIN, SENSITIVITY_MAX)
}

/// A frame cap from the file: `vsync`, `unlimited`, or a number, taken to
/// the nearest choice there is. `None` if it is none of those.
fn parse_fps(value: &str) -> Option<FrameCap> {
    match value.to_ascii_lowercase().as_str() {
        "vsync" => return Some(FrameCap::Vsync),
        "unlimited" => return Some(FrameCap::Unlimited),
        _ => {}
    }
    let n: f64 = value.parse().ok().filter(|n: &f64| n.is_finite())?;
    FPS_CHOICES
        .iter()
        .filter_map(|&c| match c {
            FrameCap::Fps(m) => Some((c, (f64::from(m) - n).abs())),
            _ => None,
        })
        .min_by(|a, b| a.1.total_cmp(&b.1))
        .map(|(c, _)| c)
}

/// A whole percentage from the file, which may be out of range. `None` if
/// it is not a number.
fn parse_percent(value: &str) -> Option<i64> {
    let x: f64 = value.parse().ok().filter(|x: &f64| x.is_finite())?;
    Some(x.round().clamp(-1.0, 1000.0) as i64)
}

/// On or off from the file, in any case: `on`, `true`, `yes` or `1`, or
/// `off`, `false`, `no` or `0`. `None` if it is none of those.
fn parse_on_off(value: &str) -> Option<bool> {
    match value.to_ascii_lowercase().as_str() {
        "on" | "true" | "yes" | "1" => Some(true),
        "off" | "false" | "no" | "0" => Some(false),
        _ => None,
    }
}

/// On or off as the file writes them.
fn on_off_text(on: bool) -> &'static str {
    if on { "on" } else { "off" }
}

/// A Discord application id from the file: digits only (no sign, no
/// spaces inside), fitting a `u64` and not zero. `None` otherwise.
fn parse_app_id(value: &str) -> Option<u64> {
    if value.is_empty() || !value.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    value.parse().ok().filter(|&id| id != 0)
}

/// Screen lines as the file writes them: `native`, or the number.
fn screen_lines_text(lines: Option<u32>) -> String {
    lines.map_or_else(|| "native".to_string(), |n| n.to_string())
}

/// Screen lines from the file or the command line: `native`, or a number
/// taken to the nearest choice there is. `None` if it is neither.
pub fn parse_screen_lines(value: &str) -> Option<Option<u32>> {
    if value.trim().eq_ignore_ascii_case("native") {
        return Some(None);
    }
    let n: f64 = value.trim().parse().ok().filter(|n: &f64| n.is_finite())?;
    SCREEN_LINES_CHOICES
        .iter()
        .filter_map(|&c| c.map(|m| (c, (f64::from(m) - n).abs())))
        .min_by(|a, b| a.1.total_cmp(&b.1))
        .map(|(c, _)| c)
}

/// The gain for `percent` volume: 1 at 100%, exactly 0 at 0%, and between
/// them loudness (not raw gain) in proportion to the setting. Heard
/// loudness goes roughly as gain to the power 0.6 (it doubles every 10 dB),
/// so the gain is the setting to the power 1 / 0.6: half way is 10 dB down,
/// a quarter 20 dB.
pub fn volume_gain(percent: u32) -> f32 {
    if percent == 0 {
        return 0.0;
    }
    let x = (percent.min(VOLUME_MAX) as f32) / VOLUME_MAX as f32;
    x.powf(1.0 / 0.6)
}

/// Where the settings file goes: beside the game's executable. What was kept
/// in `%APPDATA%` before is copied there first, if need be. Worked out once,
/// so the settings and the saves always share a folder.
pub fn default_path() -> Option<PathBuf> {
    static PATH: OnceLock<Option<PathBuf>> = OnceLock::new();
    PATH.get_or_init(|| {
        let exe = std::env::current_exe().ok()?;
        let roaming = std::env::var_os("APPDATA").map(PathBuf::from);
        Some(bring_over(exe.parent()?, roaming.as_deref()))
    })
    .clone()
}

/// Copies the settings and saves from their old folder in `roaming` to
/// `dir`, unless `dir` has some already. The old ones are left as they were.
/// Gives where the settings file then is: in the old folder still if the
/// saves would not copy, and the next start tries again.
fn bring_over(dir: &Path, roaming: Option<&Path>) -> PathBuf {
    let file = dir.join(FILE_NAME);
    let saves = dir.join(SAVES_FOLDER);
    if file.exists() || saves.exists() {
        return file;
    }
    let old = roaming.and_then(|roaming| {
        let mut folders = OLD_FOLDERS.iter().map(|name| roaming.join(name));
        folders.find(|folder| folder.is_dir())
    });
    let Some(old) = old else {
        return file;
    };
    match copy_saves(&old.join(SAVES_FOLDER), &saves) {
        // Another copy of the game may have done it just before this one.
        Err(e) if !saves.exists() => {
            eprintln!("could not copy the saves to the game's folder: {e}");
            old.join(FILE_NAME)
        }
        _ => {
            let settings = old.join(FILE_NAME);
            if settings.exists()
                && let Err(e) = std::fs::copy(settings, &file)
            {
                eprintln!("could not copy the settings to the game's folder: {e}");
            }
            file
        }
    }
}

/// Copies the saves in the folder `from`, if there is one, to a new folder
/// `to`: all of them, or on any trouble none.
fn copy_saves(from: &Path, to: &Path) -> io::Result<()> {
    // Made under another name first, so that `to` is never there in part.
    let scratch = to.with_extension(format!("{}.tmp", std::process::id()));
    let copied = std::fs::create_dir(&scratch).and_then(|()| {
        if from.is_dir() {
            for entry in std::fs::read_dir(from)? {
                let path = entry?.path();
                // Not the locks and scratch files of a copy being played.
                let kept = path
                    .extension()
                    .is_some_and(|e| e == "sav" || e == "run" || e == "cfg");
                if let Some(name) = path.file_name().filter(|_| kept) {
                    std::fs::copy(&path, scratch.join(name))?;
                }
            }
        }
        std::fs::rename(&scratch, to)
    });
    copied.inspect_err(|_| {
        let _ = std::fs::remove_dir_all(&scratch);
    })
}

/// Reads the settings at `path`. Any trouble at all gives the defaults.
pub fn load(path: &Path) -> Settings {
    match std::fs::read(path) {
        Ok(bytes) => Settings::parse(&String::from_utf8_lossy(&bytes)),
        Err(_) => Settings::default(),
    }
}

/// Writes `settings` to `path`, making its folder if need be.
pub fn save(path: &Path, settings: &Settings) -> io::Result<()> {
    write_whole(path, &settings.to_text())
}

/// Writes `text` to the file at `path`, making its folder if need be.
/// Written to a scratch file beside it and then moved over it, so a crash
/// part way through never leaves half a file; and on the disk before it is
/// moved, so losing power just after never leaves an empty one.
pub fn write_whole(path: &Path, text: &str) -> io::Result<()> {
    if let Some(dir) = path.parent().filter(|d| !d.as_os_str().is_empty()) {
        std::fs::create_dir_all(dir)?;
    }
    let mut scratch = path.as_os_str().to_owned();
    scratch.push(".tmp");
    let scratch = PathBuf::from(scratch);
    let written = File::create(&scratch).and_then(|mut file| {
        file.write_all(text.as_bytes())?;
        file.sync_all()
    });
    written
        .and_then(|()| std::fs::rename(&scratch, path))
        .inspect_err(|_| {
            let _ = std::fs::remove_file(&scratch);
        })
}

/// The settings the running game holds, and where (if anywhere) to keep
/// them. The default keeps them in memory only: what tests and the headless
/// modes get, so they never read or write the player's file.
#[derive(Debug, Clone, Default)]
pub struct Prefs {
    pub values: Settings,
    path: Option<PathBuf>,
    /// Changed since last written.
    dirty: bool,
}

impl Prefs {
    /// The settings kept in the file at `path`, read now.
    pub fn at(path: PathBuf) -> Self {
        Self {
            values: load(&path),
            path: Some(path),
            dirty: false,
        }
    }

    /// The player's own settings, from [`default_path`].
    pub fn user() -> Self {
        default_path().map_or_else(Self::default, Self::at)
    }

    /// Notes that the values changed and want writing.
    pub fn touch(&mut self) {
        self.dirty = true;
    }

    /// Whether there are changes not yet written.
    #[cfg(test)]
    pub fn is_dirty(&self) -> bool {
        self.dirty
    }

    /// Writes the file if anything changed since it was last written. A
    /// failure is reported and not retried until the next change.
    pub fn save_if_changed(&mut self) {
        if !std::mem::take(&mut self.dirty) {
            return;
        }
        if let Some(path) = &self.path
            && let Err(e) = save(path, &self.values)
        {
            eprintln!("could not save the settings: {e}");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A fresh folder under the system's temp folder for one test.
    fn scratch_dir(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "soulink-settings-test-{name}-{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        dir
    }

    #[test]
    fn the_defaults_are_how_the_game_was_before() {
        let s = Settings::default();
        assert_eq!(s.fps, FrameCap::Vsync);
        assert_eq!(s.screen_lines, None, "the window's own size: off");
        assert!(!s.fullscreen, "a window");
        assert_eq!(s.sensitivity, 1.0);
        assert_eq!(s.volume, 100);
        assert_eq!(s.volume_gain(), 1.0);
        assert_eq!(s.music, 100);
        assert_eq!(s.music_gain(), 1.0);
        assert!(s.discord, "Discord is told unless the player says not");
        assert!(s.updates, "looked for unless the player says not");
        assert_eq!(s.discord_app_id, None, "the game's own application");
        assert_eq!(Settings::parse(""), s);
    }

    #[test]
    fn text_round_trips() {
        let mut cases = vec![Settings::default()];
        for (i, &fps) in FPS_CHOICES.iter().enumerate() {
            cases.push(Settings {
                fps,
                screen_lines: SCREEN_LINES_CHOICES[i % SCREEN_LINES_CHOICES.len()],
                fullscreen: i % 4 < 2,
                sensitivity: snap_sensitivity(0.2 + 0.35 * i as f32),
                volume: (i as u32 * 13) % 101,
                music: (i as u32 * 29) % 101,
                discord: i % 2 == 0,
                updates: i % 4 > 1,
                discord_app_id: [None, Some(1), Some(731_604_219_558_812_345)][i % 3],
            });
        }
        cases.push(Settings {
            fps: FrameCap::Fps(144),
            screen_lines: Some(360),
            fullscreen: true,
            sensitivity: SENSITIVITY_MIN,
            volume: 0,
            music: 0,
            discord: false,
            updates: false,
            discord_app_id: Some(u64::MAX),
        });
        cases.push(Settings {
            discord_app_id: Some(u64::MAX - 1),
            ..Settings::default()
        });
        for s in cases {
            let text = s.to_text();
            assert_eq!(Settings::parse(&text), s, "{text}");
        }
        let text = Settings {
            fps: FrameCap::Fps(165),
            screen_lines: Some(480),
            fullscreen: true,
            sensitivity: 1.25,
            volume: 40,
            music: 25,
            ..Settings::default()
        }
        .to_text();
        assert!(text.contains("\nfps_cap = 165\n"), "{text}");
        assert!(text.contains("\nscreen_lines = 480\n"), "{text}");
        assert!(text.contains("\nfullscreen = on\n"), "{text}");
        assert!(text.contains("\nmouse_sensitivity = 1.25\n"), "{text}");
        assert!(text.contains("\nvolume = 40\nmusic = 25\n"), "{text}");
        assert!(text.contains("\ndiscord_presence = on\n"), "{text}");
        assert!(text.ends_with("\ncheck_for_updates = on\n"), "{text}");
        let text = Settings::default().to_text();
        assert!(text.contains("\nscreen_lines = native\n"), "{text}");
        assert!(text.contains("\nfullscreen = off\n"), "{text}");
        let text = Settings {
            discord: false,
            updates: false,
            discord_app_id: Some(u64::MAX),
            ..Settings::default()
        }
        .to_text();
        assert!(text.contains("\ndiscord_presence = off\n"), "{text}");
        assert!(text.contains("\ncheck_for_updates = off\n"), "{text}");
        assert!(
            text.ends_with("\ndiscord_app_id = 18446744073709551615\n"),
            "{text}"
        );
    }

    #[test]
    fn the_app_id_line_is_written_only_when_there_is_one() {
        let text = Settings::default().to_text();
        // The comment at the top tells of every key...
        let comment: String = text
            .lines()
            .take_while(|l| l.starts_with('#'))
            .collect::<Vec<_>>()
            .join("\n");
        assert!(comment.contains("music"), "{comment}");
        assert!(comment.contains("discord_presence"), "{comment}");
        assert!(comment.contains("discord_app_id"), "{comment}");
        assert!(comment.contains("check_for_updates"), "{comment}");
        // ...but the id gets no line of its own: there is one for each
        // setting the pause screen has, and no more.
        let lines: Vec<_> = text.lines().filter(|l| !l.starts_with('#')).collect();
        assert_eq!(
            lines,
            [
                "fps_cap = vsync",
                "screen_lines = native",
                "fullscreen = off",
                "mouse_sensitivity = 1.00",
                "volume = 100",
                "music = 100",
                "discord_presence = on",
                "check_for_updates = on",
            ]
        );
        for on in [true, false] {
            let text = Settings {
                discord: on,
                ..Settings::default()
            }
            .to_text();
            assert!(
                !text.lines().any(|l| l.starts_with("discord_app_id")),
                "{text}"
            );
        }
        let text = Settings {
            discord_app_id: Some(42),
            ..Settings::default()
        }
        .to_text();
        let ids: Vec<_> = text
            .lines()
            .filter(|l| l.starts_with("discord_app_id"))
            .collect();
        assert_eq!(ids, ["discord_app_id = 42"]);
    }

    #[test]
    fn discord_is_read_leniently_and_nonsense_is_the_default() {
        let presence = |v: &str| Settings::parse(&format!("discord_presence = {v}")).discord;
        for v in [
            "on", "ON", "On", "true", "TRUE", "yes", "Yes", "1", "  on  ",
        ] {
            assert!(presence(v), "{v:?}");
        }
        for v in [
            "off", "OFF", "Off", "false", "False", "no", "NO", "0", "\toff",
        ] {
            assert!(!presence(v), "{v:?}");
        }
        // Nonsense keeps the default, or what an earlier line said.
        for v in ["", "maybe", "2", "-1", "o n", "onn", "nope", "y", "t"] {
            assert!(presence(v), "{v:?}");
        }
        assert!(!Settings::parse("discord_presence = off\ndiscord_presence = sure").discord);
        assert!(Settings::parse("discord_presence = off\ndiscord_presence = yes").discord);
        // The key is exact, as every key is.
        assert!(Settings::parse("DISCORD_PRESENCE = off").discord);

        let id = |v: &str| Settings::parse(&format!("discord_app_id = {v}")).discord_app_id;
        assert_eq!(id("123456789012345678"), Some(123_456_789_012_345_678));
        assert_eq!(id("  7  "), Some(7));
        assert_eq!(id("0007"), Some(7));
        assert_eq!(id("18446744073709551615"), Some(u64::MAX));
        assert_eq!(id("18446744073709551614"), Some(u64::MAX - 1));
        for v in [
            "",
            "0",
            "000",
            "18446744073709551616",
            "99999999999999999999999",
            "-5",
            "+5",
            "5.0",
            "1e9",
            "12 34",
            "0x1f",
            "abc",
            "١٢٣",
        ] {
            assert_eq!(id(v), None, "{v:?}");
        }
        assert_eq!(
            Settings::parse("discord_app_id = 99\ndiscord_app_id = none").discord_app_id,
            Some(99)
        );
        assert_eq!(
            Settings::parse("discord_app_id = 99\ndiscord_app_id = 100").discord_app_id,
            Some(100)
        );
        assert_eq!(Settings::parse("Discord_App_Id = 99").discord_app_id, None);
        // Nonsense in both is the defaults, the rest untouched.
        let s = Settings::parse("volume = 40\ndiscord_presence = sometimes\ndiscord_app_id = me");
        assert_eq!(
            s,
            Settings {
                volume: 40,
                ..Settings::default()
            }
        );
    }

    #[test]
    fn updates_are_read_leniently_and_nonsense_is_the_default() {
        let updates = |v: &str| Settings::parse(&format!("check_for_updates = {v}")).updates;
        for v in ["on", "ON", "True", "yes", "1", "  on  "] {
            assert!(updates(v), "{v:?}");
        }
        for v in ["off", "OFF", "False", "no", "0", "\toff"] {
            assert!(!updates(v), "{v:?}");
        }
        // Nonsense keeps the default, or what an earlier line said.
        for v in ["", "maybe", "2", "-1", "o n", "nope"] {
            assert!(updates(v), "{v:?}");
        }
        assert!(!Settings::parse("check_for_updates = off\ncheck_for_updates = sure").updates);
        assert!(Settings::parse("check_for_updates = off\ncheck_for_updates = yes").updates);
        // The key is exact, as every key is.
        assert!(Settings::parse("CHECK_FOR_UPDATES = off").updates);
    }

    #[test]
    fn fullscreen_is_read_leniently_and_nonsense_is_the_default() {
        let full = |v: &str| Settings::parse(&format!("fullscreen = {v}")).fullscreen;
        for v in [
            "on", "ON", "On", "true", "TRUE", "yes", "Yes", "1", "  on  ",
        ] {
            assert!(full(v), "{v:?}");
        }
        for v in [
            "off", "OFF", "Off", "false", "False", "no", "NO", "0", "\toff",
        ] {
            assert!(!full(v), "{v:?}");
        }
        // Nonsense keeps the default, or what an earlier line said.
        for v in ["", "maybe", "2", "-1", "o n", "onn", "borderless", "y", "t"] {
            assert!(!full(v), "{v:?}");
        }
        assert!(Settings::parse("fullscreen = on\nfullscreen = sure").fullscreen);
        assert!(!Settings::parse("fullscreen = on\nfullscreen = no").fullscreen);
        // The key is exact, as every key is.
        assert!(!Settings::parse("FULLSCREEN = on").fullscreen);
        // Nonsense in it leaves the rest untouched.
        let s = Settings::parse("volume = 40\nfullscreen = sometimes\ndiscord_presence = off");
        assert_eq!(
            s,
            Settings {
                volume: 40,
                discord: false,
                ..Settings::default()
            }
        );
        // The comment at the top of the file tells of it.
        let text = Settings::default().to_text();
        assert!(
            text.lines()
                .any(|l| l.starts_with('#') && l.contains("fullscreen is on or off")),
            "{text}"
        );
    }

    #[test]
    fn a_file_from_before_fullscreen_reads_as_a_window() {
        // As an earlier build wrote it, word for word.
        let old = "# Dungeon Engine settings. fps_cap is vsync, unlimited or a number\n\
                   # of frames a second; screen_lines is native or how many lines of\n\
                   # pixels to draw the world in (720, 540, 480 or 360);\n\
                   # mouse_sensitivity is a multiple of the default\n\
                   # (0.2 to 3.0); volume is a percentage;\n\
                   # discord_presence is on or off, whether Discord shows what you\n\
                   # are doing in the game. A line discord_app_id = a number may be\n\
                   # added: the id of a Discord application of your own, to show\n\
                   # under in place of the game's. Leave it out to use the game's.\n\
                   fps_cap = 144\n\
                   screen_lines = 480\n\
                   mouse_sensitivity = 1.25\n\
                   volume = 40\n\
                   discord_presence = off\n\
                   discord_app_id = 42\n";
        let s = Settings::parse(old);
        assert_eq!(
            s,
            Settings {
                fps: FrameCap::Fps(144),
                screen_lines: Some(480),
                fullscreen: false,
                sensitivity: 1.25,
                volume: 40,
                music: 100,
                discord: false,
                updates: true,
                discord_app_id: Some(42),
            }
        );
        // Written again, it gains the lines and keeps the rest.
        let again = s.to_text();
        assert!(
            again.contains("\nscreen_lines = 480\nfullscreen = off\nmouse_sensitivity = 1.25\n"),
            "{again}"
        );
        assert!(
            again.ends_with(
                "\nvolume = 40\nmusic = 100\ndiscord_presence = off\n\
                 check_for_updates = on\ndiscord_app_id = 42\n"
            ),
            "{again}"
        );
        assert_eq!(Settings::parse(&again), s);
    }

    #[test]
    fn a_file_from_before_discord_reads_as_its_defaults() {
        // As an earlier build wrote it, word for word.
        let old = "# Dungeon Engine settings. fps_cap is vsync, unlimited or a number\n\
                   # of frames a second; screen_lines is native or how many lines of\n\
                   # pixels to draw the world in (720, 540, 480 or 360);\n\
                   # mouse_sensitivity is a multiple of the default\n\
                   # (0.2 to 3.0); volume is a percentage.\n\
                   fps_cap = 144\n\
                   screen_lines = 480\n\
                   mouse_sensitivity = 1.25\n\
                   volume = 40\n";
        let s = Settings::parse(old);
        assert_eq!(
            s,
            Settings {
                fps: FrameCap::Fps(144),
                screen_lines: Some(480),
                sensitivity: 1.25,
                volume: 40,
                ..Settings::default()
            }
        );
        assert!(s.discord);
        assert_eq!(s.discord_app_id, None);
        // Written again, it gains the presence line and keeps the rest.
        let again = s.to_text();
        assert!(again.contains("\ndiscord_presence = on\n"), "{again}");
        assert_eq!(Settings::parse(&again), s);
    }

    #[test]
    fn the_file_is_read_forgivingly() {
        let s = Settings::parse(
            "  # a comment\n\
             \n\
             nonsense line\n\
             colour = mauve\n\
             FPS_CAP = 60\n\
             fps_cap=Unlimited\r\n\
             \tmouse_sensitivity   =   2.5   \n\
             SCREEN_LINES = 360\n\
             screen_lines =  540 \n\
             volume = 35.4\n\
             music = 64.6\n",
        );
        assert_eq!(s.fps, FrameCap::Unlimited, "keys are exact, values not");
        assert_eq!(s.screen_lines, Some(540));
        assert_eq!(s.sensitivity, 2.5);
        assert_eq!((s.volume, s.music), (35, 65));
        // Out of range clamps; nonsense keeps the default.
        let s =
            Settings::parse("mouse_sensitivity = 50\nvolume = 250\nmusic = 250\nfps_cap = 1000");
        assert_eq!(
            (s.fps, s.sensitivity, s.volume, s.music),
            (FrameCap::Fps(240), 3.0, 100, 100)
        );
        let s = Settings::parse("mouse_sensitivity = -1\nvolume = -20\nmusic = -20\nfps_cap = 0");
        assert_eq!(
            (s.fps, s.sensitivity, s.volume, s.music),
            (FrameCap::Fps(30), 0.2, 0, 0)
        );
        let s = Settings::parse(
            "mouse_sensitivity = NaN\nvolume = inf\nmusic = loud\nfps_cap = fast\nvolume\n= 3\n",
        );
        assert_eq!(s, Settings::default());
        // Screen lines: native in any case, nonsense the default, and any
        // number to the nearest choice, the ends included.
        let lines = |v: &str| Settings::parse(&format!("screen_lines = {v}")).screen_lines;
        assert_eq!(lines("NATIVE"), None);
        assert_eq!(
            Settings::parse("screen_lines = 360\nscreen_lines = Native").screen_lines,
            None
        );
        for v in ["chunky", "", "NaN", "inf", "-inf", "1e999"] {
            assert_eq!(lines(v), None, "{v:?}");
        }
        assert_eq!(
            Settings::parse("screen_lines = 480\nscreen_lines = lots").screen_lines,
            Some(480)
        );
        assert_eq!(lines("600"), Some(540));
        assert_eq!(lines("650"), Some(720));
        assert_eq!(lines("500"), Some(480));
        assert_eq!(lines("400.5"), Some(360));
        assert_eq!(lines("2160"), Some(720));
        assert_eq!(lines("0"), Some(360));
        assert_eq!(lines("-90"), Some(360));
        // A number between the choices goes to the nearest.
        assert_eq!(Settings::parse("fps_cap = 75").fps, FrameCap::Fps(60));
        assert_eq!(Settings::parse("fps_cap = 150").fps, FrameCap::Fps(144));
        // Off-step sensitivities land on a step; the last of a key wins.
        let s = Settings::parse("mouse_sensitivity = 1.234\nvolume = 10\nvolume = 20");
        assert_eq!((s.sensitivity, s.volume), (1.25, 20));
        // Garbage bytes are no trouble either.
        assert_eq!(Settings::parse("\u{0}\u{fffd}=\u{7f}"), Settings::default());
    }

    #[test]
    fn values_are_clamped_and_stepped() {
        let mut s = Settings::default();
        assert!(!s.step_fps(-1, false), "already at the start");
        assert!(s.step_fps(-1, true));
        assert_eq!(s.fps, FrameCap::Unlimited);
        assert!(!s.step_fps(1, false));
        assert!(s.step_fps(1, true));
        assert_eq!(s.fps, FrameCap::Vsync);
        assert!(s.step_fps(2, false));
        assert_eq!(s.fps, FrameCap::Fps(60));
        // A cap not on the list counts as the first.
        s.fps = FrameCap::Fps(75);
        assert_eq!(s.fps_index(), 0);

        // Screen lines step the same way, from Native to the fewest.
        assert_eq!(s.screen_lines, None);
        assert!(!s.step_screen_lines(-1, false), "already at the start");
        assert!(s.step_screen_lines(1, false));
        assert_eq!(s.screen_lines, Some(720));
        assert!(s.step_screen_lines(3, false));
        assert_eq!(s.screen_lines, Some(360));
        assert!(!s.step_screen_lines(1, false), "already at the end");
        assert!(s.step_screen_lines(1, true));
        assert_eq!(s.screen_lines, None, "round to the start");
        assert!(s.step_screen_lines(-1, true));
        assert_eq!(s.screen_lines, Some(360));
        assert!(s.step_screen_lines(-2, false));
        assert_eq!(s.screen_lines, Some(540));
        // A count not on the list counts as the first.
        s.screen_lines = Some(1000);
        assert_eq!(s.screen_lines_index(), 0);
        s.screen_lines = None;

        assert!(s.step_sensitivity(1));
        assert_eq!(s.sensitivity, 1.05);
        assert!(s.step_sensitivity(-3));
        assert_eq!(s.sensitivity, 0.9);
        assert!(s.set_sensitivity(100.0));
        assert_eq!(s.sensitivity, SENSITIVITY_MAX);
        assert!(!s.step_sensitivity(1));
        assert!(!s.set_sensitivity(f32::NAN));
        s.set_sensitivity(0.0);
        assert_eq!(s.sensitivity, SENSITIVITY_MIN);
        // Many steps up and down come back exactly.
        for _ in 0..30 {
            s.step_sensitivity(1);
        }
        for _ in 0..30 {
            s.step_sensitivity(-1);
        }
        assert_eq!(s.sensitivity, SENSITIVITY_MIN);

        assert!(s.set_volume(-5));
        assert_eq!(s.volume, 0);
        assert!(!s.set_volume(0));
        assert!(s.set_volume(500));
        assert_eq!(s.volume, 100);

        assert!(s.set_music(-5));
        assert_eq!((s.music, s.music_gain()), (0, 0.0), "0% is silence");
        assert!(!s.set_music(0));
        assert_eq!(s.volume, 100, "the sounds are left alone");
        assert!(s.set_music(500));
        assert_eq!(s.music, 100);

        assert!(s.discord);
        assert!(!s.set_discord(true), "already on");
        assert!(s.set_discord(false));
        assert!(!s.discord);
        assert!(!s.set_discord(false), "already off");
        assert!(s.set_discord(true));
        assert!(s.discord);

        assert!(s.updates);
        assert!(!s.set_updates(true), "already on");
        assert!(s.set_updates(false));
        assert!(!s.updates);
        assert!(!s.set_updates(false), "already off");
        assert!(s.set_updates(true));
        assert!(s.updates);

        assert!(!s.fullscreen);
        assert!(!s.set_fullscreen(false), "already off");
        assert!(s.set_fullscreen(true));
        assert!(s.fullscreen);
        assert!(!s.set_fullscreen(true), "already on");
        assert!(s.set_fullscreen(false));
        assert!(!s.fullscreen);
    }

    #[test]
    fn the_volume_taper_is_even_to_the_ear() {
        assert_eq!(volume_gain(0), 0.0, "0% is silence");
        assert_eq!(volume_gain(100), 1.0);
        assert_eq!(volume_gain(1000), 1.0);
        let mut last = 0.0;
        for p in 1..=100 {
            let g = volume_gain(p);
            assert!(g > last, "{p}%");
            last = g;
        }
        let db = |p| 20.0 * volume_gain(p).log10();
        // Half way sounds half as loud: about 10 dB down, not 6.
        assert!((db(50) + 10.0).abs() < 0.5, "{}", db(50));
        assert!((db(25) + 20.0).abs() < 0.5, "{}", db(25));
        // The lowest step is quiet but there.
        assert!(db(1) < -50.0 && db(1) > -80.0, "{}", db(1));
    }

    #[test]
    fn what_was_kept_in_appdata_is_copied_beside_the_game() {
        let base = scratch_dir("bring-over");
        let (dir, roaming) = (base.join("game"), base.join("roaming"));
        std::fs::create_dir_all(&dir).unwrap();
        let file = dir.join(FILE_NAME);
        let read = |path: PathBuf| std::fs::read_to_string(path).unwrap();
        let count = || std::fs::read_dir(&dir).unwrap().count();
        // Nothing was kept before: nothing is made.
        assert_eq!(bring_over(&dir, None), file);
        assert_eq!(bring_over(&dir, Some(&roaming)), file);
        assert_eq!(count(), 0);
        // The later of the two old folders is the one taken.
        let [old, older] = OLD_FOLDERS.map(|name| roaming.join(name));
        write_whole(&older.join(SAVES_FOLDER).join("z.sav"), "older").unwrap();
        write_whole(&old.join(FILE_NAME), "volume = 7").unwrap();
        for name in ["a.sav", "a-1.run", "carried.cfg", "a.lock", "a.sav.tmp"] {
            write_whole(&old.join(SAVES_FOLDER).join(name), name).unwrap();
        }
        // A save that cannot be read: all stays where it was, for now.
        #[cfg(windows)]
        {
            use std::os::windows::fs::OpenOptionsExt;
            let mut alone = File::options();
            alone.read(true).share_mode(0);
            let open = alone.open(old.join(SAVES_FOLDER).join("a.sav")).unwrap();
            assert_eq!(bring_over(&dir, Some(&roaming)), old.join(FILE_NAME));
            assert_eq!(count(), 0, "nothing left half made");
            drop(open);
        }
        assert_eq!(bring_over(&dir, Some(&roaming)), file);
        assert_eq!(load(&file).volume, 7);
        let saves = dir.join(SAVES_FOLDER);
        assert_eq!(read(saves.join("a.sav")), "a.sav");
        assert_eq!(read(saves.join("a-1.run")), "a-1.run");
        assert_eq!(read(saves.join("carried.cfg")), "carried.cfg");
        assert_eq!(std::fs::read_dir(&saves).unwrap().count(), 3);
        assert_eq!(count(), 2, "the settings and the saves");
        // The old ones are still there, and are not copied over newer ones.
        write_whole(&saves.join("a.sav"), "played on").unwrap();
        assert_eq!(bring_over(&dir, Some(&roaming)), file);
        assert_eq!(read(saves.join("a.sav")), "played on");
        assert_eq!(read(old.join(SAVES_FOLDER).join("a.sav")), "a.sav");
        let _ = std::fs::remove_dir_all(&base);
    }

    #[test]
    fn saving_and_loading_a_file() {
        let dir = scratch_dir("file");
        let path = dir.join("nested").join("settings.cfg");
        // Nothing there yet: the defaults.
        assert_eq!(load(&path), Settings::default());
        let s = Settings {
            fps: FrameCap::Fps(120),
            screen_lines: Some(540),
            fullscreen: true,
            sensitivity: 0.75,
            volume: 64,
            music: 32,
            discord: false,
            updates: false,
            discord_app_id: Some(u64::MAX),
        };
        save(&path, &s).unwrap();
        assert_eq!(load(&path), s);
        // Saving again replaces it, and leaves no scratch file behind.
        let s2 = Settings {
            volume: 3,
            screen_lines: None,
            fullscreen: false,
            discord: true,
            updates: true,
            discord_app_id: None,
            ..s
        };
        save(&path, &s2).unwrap();
        assert_eq!(load(&path), s2);
        let names: Vec<_> = std::fs::read_dir(path.parent().unwrap())
            .unwrap()
            .map(|e| e.unwrap().file_name())
            .collect();
        assert_eq!(names, ["settings.cfg"]);
        // Something that is not a settings file at all reads as defaults.
        std::fs::write(&path, [0xffu8, 0xfe, 0x00, 0x80]).unwrap();
        assert_eq!(load(&path), Settings::default());
        // A folder where the file should be: reading gives defaults and
        // writing fails without a panic.
        let blocked = dir.join("blocked");
        std::fs::create_dir_all(&blocked).unwrap();
        assert_eq!(load(&blocked), Settings::default());
        assert!(save(&blocked, &s).is_err());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn prefs_write_only_when_changed_and_only_with_a_file() {
        let dir = scratch_dir("prefs");
        let path = dir.join("settings.cfg");
        let mut prefs = Prefs::at(path.clone());
        assert_eq!(prefs.values, Settings::default());
        prefs.save_if_changed();
        assert!(!path.exists(), "nothing changed, nothing written");
        prefs.values.set_volume(30);
        prefs.touch();
        assert!(prefs.is_dirty());
        prefs.save_if_changed();
        assert!(!prefs.is_dirty());
        assert_eq!(Prefs::at(path.clone()).values.volume, 30);
        prefs.values.step_screen_lines(2, false);
        prefs.touch();
        prefs.save_if_changed();
        assert_eq!(Prefs::at(path.clone()).values.screen_lines, Some(540));
        prefs.values.set_fullscreen(true);
        prefs.touch();
        prefs.save_if_changed();
        assert!(Prefs::at(path.clone()).values.fullscreen);
        prefs.values.set_discord(false);
        prefs.touch();
        prefs.save_if_changed();
        assert!(!Prefs::at(path.clone()).values.discord);
        prefs.values.set_updates(false);
        prefs.touch();
        prefs.save_if_changed();
        assert!(!Prefs::at(path.clone()).values.updates);
        // In-memory prefs never write anywhere.
        let mut mem = Prefs::default();
        mem.values.set_volume(5);
        mem.touch();
        mem.save_if_changed();
        assert!(!mem.is_dirty());
        // A failed write is not retried every tick.
        let mut bad = Prefs::at(dir.clone());
        bad.touch();
        bad.save_if_changed();
        assert!(!bad.is_dirty());
        let _ = std::fs::remove_dir_all(&dir);
    }
}
