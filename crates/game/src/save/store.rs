//! Where saved characters are kept: a folder with a file for each, beside
//! the settings file, and with them the runs death has ended and the coin
//! the dead have passed on to whoever sets out next.
//!
//! The default keeps everything in memory and touches no file: what tests
//! and the headless modes get, so they never read or write the player's
//! own saves. Either way the game uses it the same.
//!
//! Two copies of the game may have the same folder open. The one playing a
//! character holds a [`Lock`] on it, and the other is refused it. The coin
//! passed on is locked only while it is changed, and the other waits.

use std::{
    collections::BTreeMap,
    fs::{File, OpenOptions, TryLockError},
    io,
    path::PathBuf,
    time::{Duration, Instant},
};

use super::{
    PastRun, SaveId, Summary,
    format::{Save, name_in},
    in_order, ranked,
};
use crate::{
    items::Class,
    settings::{SAVES_FOLDER, default_path},
};

/// A saved character's file is its id and this.
const EXTENSION: &str = ".sav";
/// A past run's file is its character's id, when it ended and this.
const RUN_EXTENSION: &str = ".run";
/// The file locked while a character is played is its id and this. It is
/// not the save itself, which each saving puts a new file in the place of.
const LOCK_EXTENSION: &str = ".lock";
/// The file that holds the coin passed on, as a plain number.
const CARRY_FILE: &str = "carried.cfg";
/// The longest the game stands still for another copy to be done with the
/// coin passed on: ample for a slow disk, and only ever run out by a copy
/// that hangs.
const COIN_WAIT: Duration = Duration::from_millis(500);

/// What the store's files are really kept in.
#[derive(Debug, Clone)]
enum Backing {
    /// Nowhere that lasts: file names and their text.
    Memory(BTreeMap<String, String>),
    /// This folder.
    Folder(PathBuf),
}

/// The saved characters and the coin passed on.
#[derive(Debug, Clone)]
pub struct Store {
    backing: Backing,
}

impl Default for Store {
    /// A store in memory, with nothing in it.
    fn default() -> Self {
        Self {
            backing: Backing::Memory(BTreeMap::new()),
        }
    }
}

/// A character held by this copy of the game, until this is dropped. The
/// system lets go of it if the game is killed, and a file left behind by
/// that holds nobody up.
#[derive(Debug)]
pub struct Lock {
    /// Closed, and so unlocked, only after [`Drop::drop`] has removed it:
    /// whoever locks it next can tell that it is gone.
    _file: File,
    path: PathBuf,
}

impl Drop for Lock {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.path);
    }
}

/// The character is being played in another copy of the game.
#[derive(Debug, PartialEq, Eq)]
pub struct Held;

/// Whether `id` is safe to make a file name of: letters, digits, dashes
/// and underscores, and not empty. Nothing else is ever read or written.
fn is_plain(id: &str) -> bool {
    !id.is_empty()
        && id.len() <= 64
        && id
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
}

impl Store {
    /// The saves kept in `folder`, which need not exist yet.
    pub fn at(folder: PathBuf) -> Self {
        Self {
            backing: Backing::Folder(folder),
        }
    }

    /// The player's own saves: in a `saves` folder beside their settings
    /// file ([`default_path`]), or in memory only if there
    /// is nowhere to keep them.
    pub fn user() -> Self {
        default_path()
            .and_then(|file| file.parent().map(|dir| dir.join(SAVES_FOLDER)))
            .map_or_else(Self::default, Self::at)
    }

    /// The names of the files there are.
    fn names(&self) -> Vec<String> {
        match &self.backing {
            Backing::Memory(files) => files.keys().cloned().collect(),
            Backing::Folder(dir) => {
                let Ok(entries) = std::fs::read_dir(dir) else {
                    return Vec::new();
                };
                let mut names: Vec<String> = entries
                    .filter_map(Result::ok)
                    .filter(|e| e.file_type().is_ok_and(|t| t.is_file()))
                    .filter_map(|e| e.file_name().into_string().ok())
                    .collect();
                names.sort();
                names
            }
        }
    }

    /// The text of the file called `name`.
    fn read(&self, name: &str) -> io::Result<String> {
        match &self.backing {
            Backing::Memory(files) => files
                .get(name)
                .cloned()
                .ok_or_else(|| io::Error::from(io::ErrorKind::NotFound)),
            Backing::Folder(dir) => {
                let bytes = std::fs::read(dir.join(name))?;
                Ok(String::from_utf8_lossy(&bytes).into_owned())
            }
        }
    }

    /// Writes the file called `name`, making the folder if need be, whole or
    /// not at all ([`crate::settings::write_whole`]).
    fn write(&mut self, name: &str, text: &str) -> io::Result<()> {
        match &mut self.backing {
            Backing::Memory(files) => {
                files.insert(name.to_string(), text.to_string());
                Ok(())
            }
            Backing::Folder(dir) => crate::settings::write_whole(&dir.join(name), text),
        }
    }

    /// Removes the file called `name`. One that is not there is no error.
    fn remove(&mut self, name: &str) -> io::Result<()> {
        match &mut self.backing {
            Backing::Memory(files) => {
                files.remove(name);
                Ok(())
            }
            Backing::Folder(dir) => match std::fs::remove_file(dir.join(name)) {
                Err(e) if e.kind() != io::ErrorKind::NotFound => Err(e),
                _ => Ok(()),
            },
        }
    }

    /// The file a save with this id is kept in, if the id is a fit one.
    fn file_of(id: &SaveId) -> io::Result<String> {
        if is_plain(&id.0) {
            Ok(format!("{}{EXTENSION}", id.0))
        } else {
            Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "not the name of a save",
            ))
        }
    }

    /// Every saved character there is, in listing order. A file that
    /// cannot be read as a save is left as it is and listed with why, by
    /// the name it says or else its id ([`Summary::unread`]).
    pub fn list(&self) -> Vec<Summary> {
        let mut saves = Vec::new();
        for name in self.names() {
            let Some(id) = name.strip_suffix(EXTENSION).filter(|id| is_plain(id)) else {
                continue;
            };
            let id = SaveId(id.to_string());
            match self.load(&id) {
                Ok(save) => saves.push(save.summary(id)),
                Err(why) => {
                    let who = self.read(&name).ok().and_then(|text| name_in(&text));
                    let who = who.unwrap_or_else(|| id.0.clone());
                    saves.push(Summary::unread(id, who, why));
                }
            }
        }
        in_order(saves)
    }

    /// Reads the save with this id. The error says, in plain words, why it
    /// could not be.
    pub fn load(&self, id: &SaveId) -> Result<Save, String> {
        let name = Self::file_of(id).map_err(|e| e.to_string())?;
        let text = self
            .read(&name)
            .map_err(|e| format!("the file will not open ({e})"))?;
        Save::parse(&text)
    }

    /// Writes `save` under this id, over whatever was there.
    pub fn save(&mut self, id: &SaveId, save: &Save) -> io::Result<()> {
        let name = Self::file_of(id)?;
        self.write(&name, &save.to_text())
    }

    /// Removes the save with this id, for good.
    pub fn delete(&mut self, id: &SaveId) -> io::Result<()> {
        let name = Self::file_of(id)?;
        self.remove(&name)
    }

    /// Holds the character with this id for this copy of the game, whether
    /// there is a save of it yet or not. Refused only if another copy has
    /// it: where nothing can be locked (a folder that cannot be written, a
    /// file system without locks, a store in memory) there is no lock, and
    /// the game goes on without.
    pub fn hold(&self, id: &SaveId) -> Result<Option<Lock>, Held> {
        let Backing::Folder(dir) = &self.backing else {
            return Ok(None);
        };
        if !is_plain(&id.0) {
            return Ok(None);
        }
        let path = dir.join(format!("{}{LOCK_EXTENSION}", id.0));
        let _ = std::fs::create_dir_all(dir);
        // Another copy may let go, and remove the file, between its being
        // opened here and locked: then it is another file that counts.
        for _ in 0..3 {
            let mut options = OpenOptions::new();
            let Ok(file) = options.write(true).create(true).open(&path) else {
                return Ok(None);
            };
            match file.try_lock() {
                Ok(()) if path.exists() => return Ok(Some(Lock { _file: file, path })),
                Ok(()) => {}
                Err(TryLockError::WouldBlock) => return Err(Held),
                Err(TryLockError::Error(_)) => return Ok(None),
            }
        }
        Ok(None)
    }

    /// Whether there is a save with this id.
    pub fn has(&self, id: &SaveId) -> bool {
        Self::file_of(id).is_ok_and(|name| self.names().contains(&name))
    }

    /// An id no save has yet, for a new character of `class` on a run with
    /// this seed: the class and eight digits from the seed, e.g.
    /// `ranger-03fa91c2`, with a number after it if that is taken. It comes
    /// held ([`Store::hold`]), so that no other copy of the game is given
    /// the same before it is saved.
    pub fn new_id(&self, class: Class, seed: u64) -> (SaveId, Option<Lock>) {
        let folded = (seed ^ (seed >> 32)) as u32;
        let base = format!("{}-{folded:08x}", class.name().to_ascii_lowercase());
        std::iter::once(base.clone())
            .chain((2u32..).map(|n| format!("{base}-{n}")))
            .map(SaveId)
            .find_map(|id| {
                // Held first and looked for after: the copy that let go of
                // it may just have saved it.
                let lock = self.hold(&id).ok()?;
                (!self.has(&id)).then_some((id, lock))
            })
            .expect("there is always another number")
    }

    /// Keeps the `run` that the character with this id has ended. Never over
    /// another: an id comes again when a seed does, so the file is named for
    /// when the run ended too, with a number after it if that is taken.
    pub fn record(&mut self, id: &SaveId, run: &PastRun) -> io::Result<()> {
        // Refused unless the id is a fit one.
        Self::file_of(id)?;
        let base = format!("{}-{}", id.0, run.ended_at);
        let taken = self.names();
        let name = std::iter::once(format!("{base}{RUN_EXTENSION}"))
            .chain((2u32..).map(|n| format!("{base}-{n}{RUN_EXTENSION}")))
            .find(|name| !taken.contains(name))
            .expect("there is always another number");
        self.write(&name, &run.to_text())
    }

    /// Every past run there is, ranked ([`super::ranked`]). A file that
    /// cannot be read as one is passed over, and left as it is.
    pub fn past_runs(&self) -> Vec<PastRun> {
        let names = self.names().into_iter();
        let runs = names
            .filter(|name| name.ends_with(RUN_EXTENSION))
            .filter_map(|name| PastRun::parse(&self.read(&name).ok()?).ok());
        ranked(runs.collect())
    }

    /// The coin the dead have passed on and nobody has yet set out with.
    pub fn carried(&self) -> u64 {
        self.read(CARRY_FILE)
            .ok()
            .and_then(|text| text.trim().parse().ok())
            .unwrap_or(0)
    }

    /// Keeps other copies of the game off the coin passed on until what
    /// this gives is dropped, waiting for one that is at it. An error if it
    /// is not done within [`COIN_WAIT`]; where nothing can be locked there
    /// is no lock, as with [`Store::hold`].
    fn hold_coin(&self) -> io::Result<Option<File>> {
        let Backing::Folder(dir) = &self.backing else {
            return Ok(None);
        };
        let _ = std::fs::create_dir_all(dir);
        // Never removed, so that all lock the same file. No id has a dot in
        // it, so it is no character's lock either.
        let path = dir.join(format!("{CARRY_FILE}{LOCK_EXTENSION}"));
        let mut options = OpenOptions::new();
        let Ok(file) = options.write(true).create(true).open(path) else {
            return Ok(None);
        };
        let began = Instant::now();
        loop {
            match file.try_lock() {
                Ok(()) => return Ok(Some(file)),
                Err(TryLockError::Error(_)) => return Ok(None),
                Err(TryLockError::WouldBlock) if began.elapsed() < COIN_WAIT => {
                    std::thread::sleep(Duration::from_millis(1));
                }
                Err(TryLockError::WouldBlock) => {
                    return Err(io::Error::new(
                        io::ErrorKind::TimedOut,
                        "another copy of the game is at it",
                    ));
                }
            }
        }
    }

    /// Adds `coins` to what is passed on.
    pub fn pass_on(&mut self, coins: u64) -> io::Result<()> {
        if coins == 0 {
            return Ok(());
        }
        let _lock = self.hold_coin()?;
        let total = self.carried().saturating_add(coins);
        self.write(CARRY_FILE, &format!("{total}\n"))
    }

    /// Takes all the coin passed on, leaving none: a new character sets
    /// out with it. If the store cannot be written to, or another copy of
    /// the game will not let go of it, nothing is taken (or the same coin
    /// would be had again and again).
    pub fn take_carried(&mut self) -> u64 {
        if self.carried() == 0 {
            return 0;
        }
        let taken = self.hold_coin().and_then(|_lock| {
            let coins = self.carried();
            if coins > 0 {
                self.remove(CARRY_FILE)?;
            }
            Ok(coins)
        });
        taken.unwrap_or_else(|e| {
            eprintln!("could not take the coin passed on: {e}");
            0
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::save::{Where, format::tests::sample, past_samples};

    /// A fresh folder under the system's temp folder for one test.
    fn scratch_dir(name: &str) -> PathBuf {
        let dir =
            std::env::temp_dir().join(format!("soulink-saves-test-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        dir
    }

    fn id(text: &str) -> SaveId {
        SaveId(text.to_string())
    }

    /// The same things asked of a store, wherever it keeps them.
    fn keeps_saves(mut store: Store) {
        assert!(store.list().is_empty());
        assert!(store.load(&id("nobody")).is_err());
        assert!(!store.has(&id("nobody")));

        let mage = sample(Class::Mage);
        let mut ranger = sample(Class::Ranger);
        ranger.saved_at += 50;
        let mut older = sample(Class::Ranger);
        older.saved_at -= 50;
        store.save(&id("m"), &mage).unwrap();
        store.save(&id("r-new"), &ranger).unwrap();
        store.save(&id("r-old"), &older).unwrap();
        assert!(store.has(&id("m")));

        // Listed by class, and within one the last saved first.
        let ids: Vec<_> = store.list().into_iter().map(|s| s.id.0).collect();
        assert_eq!(ids, ["r-new", "r-old", "m"]);
        let back = store.load(&id("m")).unwrap();
        assert_eq!(back.seed, mage.seed);
        assert_eq!(back.character.inventory, mage.character.inventory);

        // Saving again replaces; each save is its own.
        let mut moved = mage.clone();
        moved.depth = 9;
        moved.kills = 99;
        store.save(&id("m"), &moved).unwrap();
        let listed = store.list();
        assert_eq!(listed.len(), 3);
        let m = listed.iter().find(|s| s.id == id("m")).unwrap();
        assert_eq!((m.at, m.kills), (Where::Floor { depth: 9 }, 99));
        assert_eq!(store.load(&id("r-old")).unwrap().saved_at, older.saved_at);

        // Deleting takes one away and is no trouble twice over.
        store.delete(&id("r-new")).unwrap();
        store.delete(&id("r-new")).unwrap();
        let ids: Vec<_> = store.list().into_iter().map(|s| s.id.0).collect();
        assert_eq!(ids, ["r-old", "m"]);
        assert!(store.load(&id("r-new")).is_err());
    }

    /// Coin passed on waits until it is taken, once.
    fn keeps_coin(mut store: Store) {
        assert_eq!(store.carried(), 0);
        assert_eq!(store.take_carried(), 0);
        store.pass_on(0).unwrap();
        store.pass_on(40).unwrap();
        store.pass_on(2).unwrap();
        assert_eq!(store.carried(), 42);
        assert_eq!(store.take_carried(), 42);
        assert_eq!(store.carried(), 0);
        assert_eq!(store.take_carried(), 0);
        store.pass_on(u64::MAX).unwrap();
        store.pass_on(5).unwrap();
        assert_eq!(store.take_carried(), u64::MAX);
        // It is no save, and never listed as one.
        store.pass_on(7).unwrap();
        assert!(store.list().is_empty());
    }

    /// Every run recorded is had back, ranked, whoever's it was.
    fn keeps_runs(mut store: Store) {
        assert!(store.past_runs().is_empty());
        let runs = past_samples();
        for run in runs.iter().rev() {
            store.record(&id("a"), run).unwrap();
        }
        assert_eq!(store.past_runs(), runs);
        // The same id in the same second is another run still.
        store.record(&id("a"), &runs[0]).unwrap();
        store.record(&id("a"), &runs[0]).unwrap();
        let again = store.past_runs();
        assert_eq!(again.len(), runs.len() + 2);
        assert_eq!(again[..3], [&runs[0], &runs[0], &runs[0]].map(Clone::clone));
        assert!(store.record(&id("../up"), &runs[0]).is_err());
        // They are no saves, and never listed as any.
        assert!(store.list().is_empty());
        // One that is no such file hides none of the others, and is kept.
        store.write("b.run", "name = Dag\n").unwrap();
        assert_eq!(store.past_runs(), again);
        assert!(store.read("b.run").is_ok());
    }

    #[test]
    fn a_store_in_memory_keeps_saves_and_runs_and_coin() {
        keeps_saves(Store::default());
        keeps_runs(Store::default());
        keeps_coin(Store::default());
    }

    #[test]
    fn a_store_in_a_folder_keeps_saves_and_runs_and_coin() {
        let dir = scratch_dir("folder");
        // The folder is made when first written to, and not before.
        keeps_saves(Store::at(dir.join("nested").join("saves")));
        assert!(dir.join("nested").join("saves").join("m.sav").is_file());
        keeps_runs(Store::at(dir.join("runs")));
        keeps_coin(Store::at(dir.join("coin")));
        // What one store wrote another finds: that is the point of it.
        let mut first = Store::at(dir.join("shared"));
        first.save(&id("a"), &sample(Class::Barbarian)).unwrap();
        first.pass_on(12).unwrap();
        let second = Store::at(dir.join("shared"));
        assert_eq!(second.list().len(), 1);
        assert_eq!(second.carried(), 12);
        // No scratch files are left behind, only what the coin is locked by.
        let names = second.names();
        assert_eq!(names, ["a.sav", "carried.cfg", "carried.cfg.lock"]);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn what_cannot_be_read_is_listed_last_with_why_and_left_alone() {
        let dir = scratch_dir("junk");
        let mut store = Store::at(dir.clone());
        store.save(&id("good"), &sample(Class::Mage)).unwrap();
        std::fs::write(
            dir.join("broken.sav"),
            "version = 1\nname = Dag\nclass = bard\n",
        )
        .unwrap();
        std::fs::write(dir.join("bytes.sav"), [0xffu8, 0xfe, 0x00]).unwrap();
        std::fs::write(dir.join("notes.txt"), "not a save").unwrap();
        std::fs::write(dir.join("odd name.sav"), sample(Class::Mage).to_text()).unwrap();
        std::fs::create_dir_all(dir.join("folder.sav")).unwrap();
        let listed = store.list();
        let rows: Vec<_> = listed
            .iter()
            .map(|s| (s.id.0.as_str(), s.name.as_str(), s.unread.as_deref()))
            .collect();
        assert_eq!(
            rows,
            [
                ("good", listed[0].name.as_str(), None),
                ("broken", "Dag", Some("class: no such class as \"bard\"")),
                ("bytes", "bytes", Some("version is missing")),
            ]
        );
        assert!(store.load(&id("broken")).is_err());
        // Nothing was deleted or rewritten for being unreadable.
        assert!(dir.join("broken.sav").is_file());
        assert!(dir.join("notes.txt").is_file());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn only_plain_names_are_ever_files() {
        let dir = scratch_dir("names");
        let mut store = Store::at(dir.join("saves"));
        let save = sample(Class::Barbarian);
        for bad in ["", "..", "../up", "a/b", "a\\b", "a.sav", "con:", "sp ace"] {
            assert!(store.save(&id(bad), &save).is_err(), "{bad:?}");
            assert!(store.load(&id(bad)).is_err(), "{bad:?}");
            assert!(store.delete(&id(bad)).is_err(), "{bad:?}");
            assert!(!store.has(&id(bad)), "{bad:?}");
        }
        assert!(store.save(&id(&"x".repeat(65)), &save).is_err());
        assert!(!dir.exists(), "nothing was written anywhere");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_new_characters_id_is_its_class_and_its_own() {
        let mut store = Store::default();
        let (first, _) = store.new_id(Class::Ranger, 0x0000_0001_03fa_91c3);
        assert_eq!(first.0, "ranger-03fa91c2");
        assert!(is_plain(&first.0));
        // Until it is saved the name is still free.
        assert_eq!(store.new_id(Class::Ranger, 0x0000_0001_03fa_91c3).0, first);
        store.save(&first, &sample(Class::Ranger)).unwrap();
        let (second, _) = store.new_id(Class::Ranger, 0x0000_0001_03fa_91c3);
        assert_eq!(second.0, "ranger-03fa91c2-2");
        store.save(&second, &sample(Class::Ranger)).unwrap();
        assert_eq!(
            store.new_id(Class::Ranger, 0x0000_0001_03fa_91c3).0.0,
            "ranger-03fa91c2-3"
        );
        assert_eq!(store.new_id(Class::Mage, 0).0.0, "mage-00000000");
    }

    /// Two stores in one process stand in for two copies of the game: a
    /// lock belongs to the file as it was opened, not to the process.
    #[test]
    fn a_character_is_held_by_one_store_at_a_time() {
        let dir = scratch_dir("held");
        let mut mine = Store::at(dir.clone());
        let theirs = Store::at(dir.clone());
        let lock = mine.hold(&id("a")).unwrap();
        assert!(lock.is_some());
        assert_eq!(theirs.hold(&id("a")).unwrap_err(), Held);
        assert!(theirs.hold(&id("b")).unwrap().is_some(), "another is free");
        // Saving does not let go of it, nor is the lock listed.
        mine.save(&id("a"), &sample(Class::Mage)).unwrap();
        mine.save(&id("a"), &sample(Class::Mage)).unwrap();
        assert_eq!(theirs.hold(&id("a")).unwrap_err(), Held);
        assert_eq!(theirs.names(), ["a.lock", "a.sav"]);
        assert_eq!(theirs.list().len(), 1);
        // Let go of, it leaves nothing behind and can be had again.
        drop(lock);
        assert_eq!(theirs.names(), ["a.sav"]);
        assert!(theirs.hold(&id("a")).unwrap().is_some());
        // Nor does a file left by a game that was killed hold anybody up.
        std::fs::write(dir.join("a.lock"), "").unwrap();
        assert!(theirs.hold(&id("a")).unwrap().is_some());
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// Many deaths and new characters at once, each in a store of its own,
    /// as in that many copies of the game.
    #[test]
    fn coin_passed_on_is_had_once_however_many_are_at_it() {
        let dir = scratch_dir("coin-race");
        let (mut passed, mut taken) = (0, 0);
        std::thread::scope(|scope| {
            let copies: Vec<_> = (1..=8u64)
                .map(|coins| {
                    let mut store = Store::at(dir.clone());
                    scope.spawn(move || {
                        let (mut passed, mut taken) = (0, 0);
                        for _ in 0..50 {
                            // Kept off it too long, it has added nothing.
                            passed += store.pass_on(coins).map_or(0, |()| coins);
                            taken += store.take_carried();
                        }
                        (passed, taken)
                    })
                })
                .collect();
            for copy in copies {
                let (p, t) = copy.join().unwrap();
                passed += p;
                taken += t;
            }
        });
        assert!(passed > 0);
        assert_eq!(taken + Store::at(dir.clone()).carried(), passed);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_copy_that_hangs_at_the_coin_is_not_waited_for_long() {
        let dir = scratch_dir("coin-hung");
        let mut mine = Store::at(dir.clone());
        mine.pass_on(5).unwrap();
        let hung = Store::at(dir.clone()).hold_coin().unwrap();
        assert!(hung.is_some());
        let began = Instant::now();
        assert!(mine.pass_on(3).is_err());
        assert_eq!(mine.take_carried(), 0);
        assert!(began.elapsed() < COIN_WAIT * 4);
        assert_eq!(mine.carried(), 5, "left as it was");
        // Killed, it is let go of, and the file it leaves is in nobody's way.
        drop(hung);
        assert_eq!(mine.take_carried(), 5);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn two_new_characters_are_never_given_the_same_id() {
        let dir = scratch_dir("twins");
        let (mine, theirs) = (Store::at(dir.clone()), Store::at(dir.clone()));
        // Neither has been saved yet.
        let (first, lock) = mine.new_id(Class::Mage, 0);
        let (second, _) = theirs.new_id(Class::Mage, 0);
        assert!(lock.is_some());
        assert_eq!(first, id("mage-00000000"));
        assert_eq!(second, id("mage-00000000-2"));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn where_nothing_can_be_locked_nobody_is_refused() {
        assert!(Store::default().hold(&id("a")).unwrap().is_none());
        let dir = scratch_dir("unlockable");
        // Folders where the lock's file and the saves' folder should be.
        std::fs::create_dir_all(dir.join("a.lock")).unwrap();
        std::fs::create_dir_all(dir.join("carried.cfg.lock")).unwrap();
        assert!(Store::at(dir.clone()).hold(&id("a")).unwrap().is_none());
        assert!(Store::at(dir.clone()).hold_coin().unwrap().is_none());
        keeps_coin(Store::at(dir.clone()));
        std::fs::write(dir.join("file"), "in the way").unwrap();
        let blocked = Store::at(dir.join("file"));
        assert!(blocked.hold(&id("a")).unwrap().is_none());
        let (new, lock) = blocked.new_id(Class::Mage, 0);
        assert_eq!((new, lock.is_none()), (id("mage-00000000"), true));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_folder_that_cannot_be_written_fails_without_a_panic() {
        let dir = scratch_dir("blocked");
        std::fs::create_dir_all(&dir).unwrap();
        // A file where the folder should be.
        let blocked = dir.join("saves");
        std::fs::write(&blocked, "in the way").unwrap();
        let mut store = Store::at(blocked);
        assert!(store.list().is_empty());
        assert!(store.save(&id("a"), &sample(Class::Mage)).is_err());
        assert!(store.pass_on(5).is_err());
        assert_eq!(store.carried(), 0);
        assert_eq!(store.take_carried(), 0);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
