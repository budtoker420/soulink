//! Keeping the game up to date: whether a newer release is out, and putting
//! it in this one's place when the player asks.
//!
//! Each release on GitHub has the program itself beside the zip, and a
//! small signature file. When the game opens, that file alone is fetched
//! from the latest release: it names the version. If that is newer than the
//! game, the screens before a run say so ([`Updater::line`]), and on a key
//! ([`Updater::press`]) the program is fetched, checked, put in this one's
//! place and started ([`restart_if_updated`]). Nothing is fetched unasked but
//! the signature, and nothing about the player is sent.
//!
//! What makes it safe is the signature, not where the files come from. It is
//! made with a key that is not in the repository or on GitHub, over both the
//! program and the version it is said to be, and checked against the public
//! half built in here before anything is written to disk. So nobody who
//! gets hold of the releases can pass off a program of their own, nor an old
//! release as a new one.
//!
//! Only a build made by `release/package.ps1` looks for updates, or it would
//! replace what a developer has just built.

use std::{
    ffi::OsString,
    fs::{self, File},
    io::{self, Read, Write},
    path::{Path, PathBuf},
    process::Command,
    sync::{
        Arc, OnceLock,
        atomic::{AtomicU8, Ordering::Relaxed},
        mpsc::{Receiver, TryRecvError, channel},
    },
    time::Duration,
};

use anyhow::{Context, Result, ensure};
use minisign_verify::{PublicKey, Signature};

/// The program and its signature, as a release names them.
const PROGRAM: &str = "Soulink.exe";
const SIGNATURE: &str = "Soulink.exe.minisig";
/// More than either file will ever be, so that a bad server cannot fill the
/// memory.
const PROGRAM_MOST: u64 = 256 << 20;
const SIGNATURE_MOST: u64 = 16 << 10;
/// And longer than either will ever take, so that it cannot go on for ever.
const PROGRAM_LONGEST: Duration = Duration::from_secs(30 * 60);
const SIGNATURE_LONGEST: Duration = Duration::from_secs(60);

/// Where releases come from, and the key they are signed with.
#[derive(Debug, Clone, Copy)]
struct Source {
    releases: &'static str,
    key: &'static str,
}

const OFFICIAL: Source = Source {
    releases: "https://github.com/budtoker420/soulink/releases",
    key: include_str!("../../../release/soulink.pub"),
};

/// A release's number, the later the greater.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
struct Version([u32; 3]);

impl Version {
    /// Reads "0.6.0": three plain numbers and nothing else, as it goes in an
    /// address.
    fn parse(text: &str) -> Option<Self> {
        let mut parts = text.split('.').map(|part| {
            let plain = !part.is_empty() && part.bytes().all(|b| b.is_ascii_digit());
            part.parse().ok().filter(|_| plain)
        });
        let version = [parts.next()??, parts.next()??, parts.next()??];
        parts.next().is_none().then_some(Self(version))
    }

    fn running() -> Self {
        Self::parse(env!("CARGO_PKG_VERSION")).expect("the game's own version is three numbers")
    }
}

impl std::fmt::Display for Version {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let [major, minor, patch] = self.0;
        write!(f, "{major}.{minor}.{patch}")
    }
}

/// A release that says it is newer than the game. Not to be believed until
/// its program has been checked against `signature`.
#[derive(Clone)]
struct Release {
    version: Version,
    signature: Signature,
}

#[derive(Default)]
enum State {
    /// Nothing to tell: not looked, nothing newer, or no answer.
    #[default]
    Idle,
    Looking(Receiver<Option<Release>>),
    /// There is a newer release, and what went wrong if it was tried.
    Offered(Release, Option<String>),
    /// It is being fetched, and how many percent of it have come.
    Getting(Release, Receiver<Result<(), String>>, Arc<AtomicU8>),
}

/// What there is to tell the player of a newer release, by its number.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Word {
    /// It is out.
    Out(String),
    /// It is being fetched, and how many percent of it have come.
    Getting(String, u8),
    /// It was tried, and why it did not work.
    Failed(String, String),
}

impl Word {
    /// All of it in one line, for when the card is put away.
    pub fn line(&self) -> String {
        match self {
            Word::Out(version) => format!("Update {version} is out - press U to install it"),
            Word::Getting(version, come) => format!("Getting update {version}... {come}%"),
            Word::Failed(version, why) => {
                format!("Update {version} did not work: {why} - press U to try again")
            }
        }
    }
}

/// What the game knows of a newer release, and the work of getting it. The
/// default is idle for good: what tests and the headless modes get.
#[derive(Default)]
pub struct Updater {
    state: State,
    /// For the tests of the screens: word to give, and the presses heard.
    #[cfg(test)]
    pub said: Option<Word>,
    #[cfg(test)]
    pub presses: u32,
}

impl std::fmt::Debug for Updater {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("Updater").field(&self.word()).finish()
    }
}

/// The program that is running, which an update takes the place of. Asked
/// once, while it still has its own name.
fn program() -> Option<&'static Path> {
    static PROGRAM: OnceLock<Option<PathBuf>> = OnceLock::new();
    PROGRAM
        .get_or_init(|| std::env::current_exe().ok())
        .as_deref()
}

/// Set once an update is in this program's place and the game is closing for
/// it. A player who quits while it is fetched is not brought back.
static UPDATED: OnceLock<()> = OnceLock::new();

impl Updater {
    /// Clears up after the last update and, if `wanted`, starts looking for
    /// a newer release, on a thread of its own. Idle in any but a release
    /// build.
    pub fn open(wanted: bool) -> Self {
        let Some(program) = program().filter(|_| option_env!("SOULINK_RELEASE").is_some()) else {
            return Self::default();
        };
        // It may still be closing, or in use by another copy: next time then.
        let _ = fs::remove_file(beside(program, ".old"));
        let _ = fs::remove_file(beside(program, ".new"));
        if !wanted {
            return Self::default();
        }
        let looked = on_a_thread(|| {
            newer(OFFICIAL, Version::running()).unwrap_or_else(|e| {
                eprintln!("could not look for an update: {e:#}");
                None
            })
        });
        let mut updates = Self::default();
        if let Some(answer) = looked {
            updates.state = State::Looking(answer);
        }
        updates
    }

    /// Takes in what the threads have to say. True when an update is in place
    /// and the game is to close, to be started again as the new one.
    pub fn poll(&mut self) -> bool {
        match &self.state {
            State::Looking(answer) => match answer.try_recv() {
                Err(TryRecvError::Empty) => {}
                Ok(Some(release)) => self.state = State::Offered(release, None),
                Ok(None) | Err(TryRecvError::Disconnected) => self.state = State::Idle,
            },
            State::Getting(release, answer, _) => match answer.try_recv() {
                Err(TryRecvError::Empty) => {}
                Ok(Ok(())) => {
                    self.state = State::Idle;
                    let _ = UPDATED.set(());
                    return true;
                }
                Ok(Err(why)) => self.state = State::Offered(release.clone(), Some(why)),
                Err(TryRecvError::Disconnected) => {
                    self.state = State::Offered(release.clone(), Some("it stopped".into()));
                }
            },
            State::Idle | State::Offered(..) => {}
        }
        false
    }

    /// What to tell the player on the screens before a run, if anything.
    pub fn word(&self) -> Option<Word> {
        #[cfg(test)]
        if self.said.is_some() {
            return self.said.clone();
        }
        match &self.state {
            State::Idle | State::Looking(_) => None,
            State::Offered(release, None) => Some(Word::Out(release.version.to_string())),
            State::Offered(release, Some(why)) => {
                Some(Word::Failed(release.version.to_string(), why.clone()))
            }
            State::Getting(release, _, come) => Some(Word::Getting(
                release.version.to_string(),
                come.load(Relaxed),
            )),
        }
    }

    /// The player pressed the update key: gets the release on offer.
    pub fn press(&mut self) {
        #[cfg(test)]
        {
            self.presses += 1;
        }
        let State::Offered(release, _) = &self.state else {
            return;
        };
        let release = release.clone();
        let wanted = release.clone();
        let come = Arc::new(AtomicU8::new(0));
        let told = come.clone();
        let got = on_a_thread(move || {
            let program = program().ok_or("the game's file was not found")?;
            install(OFFICIAL, &wanted, program, &told).map_err(|e| {
                eprintln!("could not update: {e:#}");
                // The outermost words are for the player.
                e.to_string()
            })
        });
        self.state = match got {
            Some(answer) => State::Getting(release, answer, come),
            None => State::Offered(release, Some("it could not start".into())),
        };
    }
}

/// Starts the new program if this one has been replaced. For when the game
/// has closed and let go of its saves.
pub fn restart_if_updated() -> Result<()> {
    if UPDATED.get().is_some()
        && let Some(program) = program()
    {
        Command::new(program).spawn().context(
            "The update is in place but would not start. Try Soulink.exe again; the \
             version before it is Soulink.exe.old, beside it",
        )?;
    }
    Ok(())
}

/// Does `work` on a thread of its own and gives where its answer will come,
/// or nothing if no thread could be had.
fn on_a_thread<T: Send + 'static>(
    work: impl FnOnce() -> T + Send + 'static,
) -> Option<Receiver<T>> {
    let (tell, answer) = channel();
    std::thread::Builder::new()
        .name("update".into())
        .spawn(move || {
            let _ = tell.send(work());
        })
        .ok()?;
    Some(answer)
}

/// `path` with `ending` after its whole name: "Soulink.exe.old".
fn beside(path: &Path, ending: &str) -> PathBuf {
    let mut name = OsString::from(path);
    name.push(ending);
    name.into()
}

/// Fetches the file at `url`, if it is no bigger than `most` and takes no
/// more than `longest`. Keeps `come` at how many percent of it have come, if
/// the server says how big it is.
fn fetch(url: &str, most: u64, longest: Duration, come: &AtomicU8) -> Result<Vec<u8>> {
    use ureq::tls::{RootCerts, TlsConfig, TlsProvider};
    let tls = TlsConfig::builder()
        .provider(TlsProvider::NativeTls)
        .root_certs(RootCerts::PlatformVerifier)
        .build();
    let agent = ureq::Agent::new_with_config(
        ureq::Agent::config_builder()
            .tls_config(tls)
            // Redirects too. (The tests have a server with no certificate.)
            .https_only(!cfg!(test))
            .user_agent("Soulink")
            .timeout_global(Some(longest))
            .timeout_connect(Some(Duration::from_secs(15)))
            .timeout_recv_response(Some(Duration::from_secs(30)))
            .timeout_per_read(Some(Duration::from_secs(30)))
            .build(),
    );
    let mut answer = agent.get(url).call()?;
    let body = answer.body_mut();
    let whole = body.content_length().unwrap_or(0);
    let mut body = body.with_config().limit(most).reader();
    let mut bytes = Vec::new();
    while body.by_ref().take(64 << 10).read_to_end(&mut bytes)? > 0 {
        let percent = (bytes.len() as u64 * 100).checked_div(whole);
        come.store(percent.unwrap_or(0).min(100) as u8, Relaxed);
    }
    Ok(bytes)
}

/// The latest release, if it says it is newer than `running`.
fn newer(from: Source, running: Version) -> Result<Option<Release>> {
    let url = format!("{}/latest/download/{SIGNATURE}", from.releases);
    let text = String::from_utf8(fetch(
        &url,
        SIGNATURE_MOST,
        SIGNATURE_LONGEST,
        &AtomicU8::new(0),
    )?)?;
    let signature = Signature::decode(&text).context("the signature makes no sense")?;
    let version = signature
        .trusted_comment()
        .strip_prefix("Soulink ")
        .and_then(Version::parse)
        .context("the signature names no version")?;
    Ok((version > running).then_some(Release { version, signature }))
}

/// Puts `release` in the place of `program`: fetched whole and checked first.
/// `come` is as [`fetch`] has it.
fn install(from: Source, release: &Release, program: &Path, come: &AtomicU8) -> Result<()> {
    let url = format!("{}/download/v{}/{PROGRAM}", from.releases, release.version);
    let bytes = fetch(&url, PROGRAM_MOST, PROGRAM_LONGEST, come).context("the download failed")?;
    // This covers the version the signature names as well as the program.
    PublicKey::decode(from.key)
        .and_then(|key| key.verify(&bytes, &release.signature, false))
        .context("the download is not a genuine one")?;
    swap(program, &bytes)
}

/// Puts a program made of `bytes` in the place of `program`, which may be
/// running, and keeps the old one beside it. On any trouble `program` is as
/// it was.
fn swap(program: &Path, bytes: &[u8]) -> Result<()> {
    const FAILED: &str = "the game's file could not be replaced";
    let (new, old) = (beside(program, ".new"), beside(program, ".old"));
    ensure!(program.is_file(), "the game's file has moved");
    let mut options = File::options();
    options.write(true).create(true).truncate(true);
    // Another copy of the game doing the same is kept out while it is written.
    #[cfg(windows)]
    std::os::windows::fs::OpenOptionsExt::share_mode(&mut options, 0);
    let mut file = options.open(&new).context(FAILED)?;
    let written = file.write_all(bytes).and_then(|()| file.sync_all());
    drop(file);
    let moved = written.and_then(|()| move_in(&new, program, &old));
    if moved.is_err() {
        ensure!(program.exists(), "the game is now Soulink.exe.old");
        let _ = fs::remove_file(&new);
    }
    moved.context(FAILED)
}

/// Moves `new` over `program`, which becomes `old`.
fn move_in(new: &Path, program: &Path, old: &Path) -> io::Result<()> {
    // Windows will not have a running program replaced, unless it goes by a
    // second name too. Done so there is a program at every moment, even if
    // the game is closed or the power goes half way.
    let _ = fs::remove_file(old);
    if fs::hard_link(program, old).is_ok() && fs::rename(new, program).is_ok() {
        return Ok(());
    }
    let _ = fs::remove_file(old);
    two_renames(new, program, old)
}

/// As [`move_in`], for a disk with no second names (exFAT, as on a USB
/// stick). Stopped between the two, it leaves only `old` and `new`.
fn two_renames(new: &Path, program: &Path, old: &Path) -> io::Result<()> {
    fs::rename(program, old)?;
    fs::rename(new, program).inspect_err(|_| {
        if let Err(e) = fs::rename(old, program) {
            eprintln!("could not put the game back from {}: {e}", old.display());
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{
        io::{BufRead, BufReader},
        net::TcpListener,
    };

    /// A key made for these tests alone, and what it signed: the bytes of
    /// [`GAME`], once as 9.8.7 and once as 0.0.1.
    const KEY: &str = "untrusted comment: minisign public key: 680E5083C2CB51DC
RWTcUcvCg1AOaDUG/O+nSukTL08yTfQ1k4OTxWPCedcPAUP3s0kmMvwU";
    const GAME: &[u8] = b"the new game";
    const SIGNED_9_8_7: &str = "untrusted comment: signature
RUTcUcvCg1AOaP5k9mNXu+XpzMKPHq9hpOnCFadsF5q9tEn4HwKfBNPVdP9CUEsfyzjj+vwLUDoLvrWPMLpw6c7vS/v7Kl8IqQw=
trusted comment: Soulink 9.8.7
QY+pA6P00QKEtM2RKCLwXel12O+x+V/869KzmnscwacXxBcOUmhntvFtj0ko5QzM0gDFQYa3DEAAgHz+THIqDA==
";
    const SIGNED_0_0_1: &str = "untrusted comment: signature
RUTcUcvCg1AOaDDY5AsOtyZLhNWVL0fqLteVc41AqlOP+Iy4rAaGbCAj46lDrE0jkXtNJU3//byXV33+t6PU6qOFTxAEbrm/9w8=
trusted comment: Soulink 0.0.1
VhcCN0skPb7mvJ1J/NaRusLEAB0ryw4AqZza+YGAjr6pmWXzvkKoJrUReOMP4ewa2s7ttwSxo4sEF/MoE0MSDg==
";
    const NOW: Version = Version([0, 5, 0]);

    impl Updater {
        /// One whose update is in place, which nobody has been told yet.
        pub fn landed() -> Self {
            let (tell, answer) = channel();
            tell.send(Ok(())).unwrap();
            let release = Release {
                version: Version([9, 8, 7]),
                signature: Signature::decode(SIGNED_9_8_7).unwrap(),
            };
            Self {
                state: State::Getting(release, answer, Arc::default()),
                ..Self::default()
            }
        }
    }

    /// A place with `signature` for its latest release and `program` for
    /// 9.8.7's, on this machine alone.
    fn serve(signature: &str, program: &[u8]) -> Source {
        let files = [
            (format!("/latest/download/{SIGNATURE}"), signature.into()),
            (format!("/download/v9.8.7/{PROGRAM}"), program.to_vec()),
        ];
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let releases = format!("http://{}", listener.local_addr().unwrap()).leak();
        std::thread::spawn(move || {
            for stream in listener.incoming() {
                let mut stream = stream.unwrap();
                let mut asked = BufReader::new(stream.try_clone().unwrap()).lines();
                let first = asked.next().unwrap().unwrap();
                while asked.next().is_some_and(|l| !l.unwrap().is_empty()) {}
                let path = first.split(' ').nth(1).unwrap();
                let found = files.iter().find(|(name, _)| name == path);
                let (code, body): (_, &[u8]) = found.map_or((404, b""), |(_, b)| (200, b));
                let head = format!(
                    "HTTP/1.1 {code} -\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                    body.len()
                );
                let _ = stream.write_all(&[head.as_bytes(), body].concat());
            }
        });
        Source { releases, key: KEY }
    }

    /// A folder of the test's own with the old game in it, and the game's file.
    fn installed(name: &str) -> (PathBuf, PathBuf) {
        let dir = std::env::temp_dir().join(format!("soulink-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        let program = dir.join(PROGRAM);
        fs::write(&program, "the old game").unwrap();
        (dir, program)
    }

    /// Checks that installing what `from` has fails, saying `why`, and leaves
    /// the old game and nothing else.
    fn refuses(name: &str, from: Source, release: &Release, why: &str) {
        let (dir, program) = installed(name);
        let e = install(from, release, &program, &AtomicU8::new(0)).unwrap_err();
        assert!(e.to_string().contains(why), "{e:#}");
        assert_eq!(fs::read(&program).unwrap(), b"the old game");
        assert_eq!(fs::read_dir(&dir).unwrap().count(), 1);
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn versions_are_three_plain_numbers_in_order() {
        let v = |text| Version::parse(text);
        assert_eq!(v("0.10.2"), Some(Version([0, 10, 2])));
        assert!(v("0.10.0") > v("0.9.9") && v("1.0.0") > v("0.99.99"));
        for bad in [
            "",
            "1",
            "1.2",
            "1.2.3.4",
            "1.2.",
            "1.2.+3",
            "1.2.-3",
            "1.2.3 ",
            "1.2.x",
            "v1.2.3",
            "1.2.3/..",
            "1.2.99999999999",
        ] {
            assert_eq!(v(bad), None, "{bad:?}");
        }
        assert_eq!(Version::running().to_string(), env!("CARGO_PKG_VERSION"));
    }

    #[test]
    fn a_newer_release_is_offered_fetched_and_put_in_place() {
        let from = serve(SIGNED_9_8_7, GAME);
        let release = newer(from, NOW).unwrap().expect("9.8.7 is newer");
        assert_eq!(release.version, Version([9, 8, 7]));
        let (dir, program) = installed("update");
        let come = AtomicU8::new(0);
        install(from, &release, &program, &come).unwrap();
        assert_eq!(come.load(Relaxed), 100);
        assert_eq!(fs::read(&program).unwrap(), GAME);
        assert_eq!(fs::read(beside(&program, ".old")).unwrap(), b"the old game");
        assert!(!beside(&program, ".new").exists());
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn the_same_or_an_older_release_is_not_offered() {
        let from = serve(SIGNED_9_8_7, GAME);
        assert!(newer(from, Version([9, 8, 7])).unwrap().is_none());
        assert!(newer(from, Version([10, 0, 0])).unwrap().is_none());
        assert!(newer(serve(SIGNED_0_0_1, GAME), NOW).unwrap().is_none());
    }

    #[test]
    fn a_program_that_was_not_signed_is_refused() {
        let from = serve(SIGNED_9_8_7, b"the bad game");
        let release = newer(from, NOW).unwrap().unwrap();
        refuses("tampered", from, &release, "not a genuine one");
    }

    #[test]
    fn an_old_release_said_to_be_new_is_refused() {
        // Genuine bytes and a genuine signature, but for the version.
        let from = serve(&SIGNED_0_0_1.replace("0.0.1", "9.8.7"), GAME);
        let release = newer(from, NOW).unwrap().expect("it says so");
        refuses("renamed", from, &release, "not a genuine one");
    }

    #[test]
    fn a_program_signed_with_another_key_is_refused() {
        let from = serve(SIGNED_9_8_7, GAME);
        let release = newer(from, NOW).unwrap().unwrap();
        let ours = Source {
            key: OFFICIAL.key,
            ..from
        };
        refuses("another-key", ours, &release, "not a genuine one");
    }

    #[test]
    fn no_answer_and_nonsense_offer_nothing() {
        assert!(newer(serve("", GAME), NOW).is_err());
        assert!(newer(serve("<html>\n\n\n", GAME), NOW).is_err());
        let unnamed = SIGNED_9_8_7.replace("Soulink 9.8.7", "Soulink ../9");
        assert!(newer(serve(&unnamed, GAME), NOW).is_err());
        let huge = "x".repeat(SIGNATURE_MOST as usize + 1);
        assert!(newer(serve(&huge, GAME), NOW).is_err());
        let nowhere = Source {
            releases: "http://127.0.0.1:1",
            key: KEY,
        };
        assert!(newer(nowhere, NOW).is_err());
        let nothing = format!("{}/nothing", serve("", GAME).releases);
        assert!(fetch(&nothing, 9, SIGNATURE_LONGEST, &AtomicU8::new(0)).is_err());
    }

    #[test]
    fn a_server_that_dawdles_is_given_up() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let url = format!("http://{}/", listener.local_addr().unwrap());
        std::thread::spawn(move || {
            let mut stream = listener.accept().unwrap().0;
            let _ = stream.write_all(b"HTTP/1.1 200 -\r\nContent-Length: 999\r\n\r\n");
            while stream.write_all(b"x").is_ok() {
                std::thread::sleep(Duration::from_millis(50));
            }
        });
        let start = std::time::Instant::now();
        let come = AtomicU8::new(0);
        assert!(fetch(&url, 999, Duration::from_secs(1), &come).is_err());
        assert!(start.elapsed() < Duration::from_secs(10));
    }

    #[test]
    fn a_swap_that_fails_leaves_the_game_as_it_was() {
        let (dir, program) = installed("stuck");
        // Something that cannot be cleared is where the old one would go.
        fs::create_dir_all(beside(&program, ".old").join("full")).unwrap();
        assert!(swap(&program, GAME).is_err());
        assert_eq!(fs::read(&program).unwrap(), b"the old game");
        assert!(!beside(&program, ".new").exists());
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    #[cfg(windows)]
    fn a_copy_that_is_writing_its_update_is_left_to_it() {
        use std::os::windows::fs::OpenOptionsExt;
        let (dir, program) = installed("both");
        let new = beside(&program, ".new");
        let mut theirs = File::options();
        let theirs = theirs.write(true).create(true).truncate(true).share_mode(0);
        let mut theirs = theirs.open(&new).unwrap();
        theirs.write_all(GAME).unwrap();
        assert!(swap(&program, b"another").is_err());
        drop(theirs);
        assert_eq!(fs::read(&new).unwrap(), GAME);
        assert_eq!(fs::read(&program).unwrap(), b"the old game");
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn a_running_program_can_be_replaced() {
        replaces_a_running_program("running", swap);
        // And on a disk with no second names.
        replaces_a_running_program("renames", |program, bytes| {
            let new = beside(program, ".new");
            fs::write(&new, bytes)?;
            Ok(two_renames(&new, program, &beside(program, ".old"))?)
        });
    }

    fn replaces_a_running_program(name: &str, swap: impl Fn(&Path, &[u8]) -> Result<()>) {
        // This test's own file, copied and run: it is held open as a game is.
        let (dir, program) = installed(name);
        fs::copy(std::env::current_exe().unwrap(), &program).unwrap();
        let mut running = Command::new(&program)
            .args(["--exact", "update::tests::sleeps_when_asked", "--ignored"])
            .stdout(std::process::Stdio::null())
            .spawn()
            .unwrap();
        std::thread::sleep(Duration::from_millis(300));
        assert!(running.try_wait().unwrap().is_none(), "it is running");
        swap(&program, GAME).unwrap();
        assert_eq!(fs::read(&program).unwrap(), GAME);
        running.kill().unwrap();
        running.wait().unwrap();
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    #[ignore = "a program for a_running_program_can_be_replaced to run"]
    fn sleeps_when_asked() {
        std::thread::sleep(Duration::from_secs(5));
    }

    #[test]
    fn the_line_and_the_key_follow_the_state() {
        let release = || Release {
            version: Version([9, 8, 7]),
            signature: Signature::decode(SIGNED_9_8_7).unwrap(),
        };
        let mut updates = Updater::default();
        updates.press();
        assert!(!updates.poll() && updates.word().is_none());

        let (tell, answer) = channel();
        updates.state = State::Looking(answer);
        assert!(!updates.poll() && updates.word().is_none());
        tell.send(Some(release())).unwrap();
        assert!(!updates.poll());
        assert!(
            updates
                .word()
                .unwrap()
                .line()
                .starts_with("Update 9.8.7 is out")
        );

        let (tell, answer) = channel();
        updates.state = State::Getting(release(), answer, Arc::new(AtomicU8::new(42)));
        assert!(!updates.poll());
        assert_eq!(
            updates.word().unwrap().line(),
            "Getting update 9.8.7... 42%"
        );
        updates.press();
        assert!(matches!(updates.state, State::Getting(..)), "one at a time");
        tell.send(Err("the download failed".into())).unwrap();
        assert!(!updates.poll());
        let line = updates.word().unwrap().line();
        assert!(line.contains("the download failed"), "{line}");

        let (tell, answer) = channel();
        updates.state = State::Getting(release(), answer, Arc::new(AtomicU8::new(42)));
        tell.send(Ok(())).unwrap();
        assert!(updates.poll(), "the game is to close");
        assert!(!updates.poll() && updates.word().is_none());
    }

    #[test]
    fn only_a_release_build_looks() {
        if option_env!("SOULINK_RELEASE").is_none() {
            assert!(matches!(Updater::open(true).state, State::Idle));
        }
    }

    /// Fetches what is really on GitHub, checks it against the real key and
    /// puts it in place of a stand-in in a folder of the test's own.
    #[test]
    #[ignore = "goes over the network"]
    fn the_published_release_installs() {
        let release = newer(OFFICIAL, Version([0, 0, 0])).unwrap().unwrap();
        let (dir, program) = installed("published");
        let come = AtomicU8::new(0);
        install(OFFICIAL, &release, &program, &come).unwrap();
        assert_eq!(come.load(Relaxed), 100, "GitHub says how big it is");
        assert!(fs::read(&program).unwrap().starts_with(b"MZ"));
        println!("installed {} in {}", release.version, dir.display());
    }
}
