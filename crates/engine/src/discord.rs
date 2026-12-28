//! Discord Rich Presence: tells the Discord client running on this machine
//! what the player is doing, so it can show it on their profile.
//!
//! The game never goes to the network for this. Discord's own client
//! listens on a local pipe (`\\.\pipe\discord-ipc-0` to `-9` on Windows, a
//! socket of the same name under the runtime or temp folder elsewhere) and
//! this talks to it there; what Discord then does with it is Discord's
//! business and the player's, by their own Discord settings.
//!
//! What goes over the pipe is frames: two little-endian `u32`s, an opcode
//! and a length, then that many bytes of JSON. The first frame is a
//! handshake naming the application (the id the Discord developer portal
//! gives it: no id, no presence); Discord answers that it is ready, or
//! hangs up if it does not know the id. After that each frame sets the
//! activity, and Discord answers each one. Hanging up takes the game off
//! the profile again.
//!
//! All of it happens on a thread of its own ([`Presence::open`]), so a
//! Discord that is slow, stuck or not there never costs the game a frame.
//! Nothing here fails out loud: with no Discord the thread looks for one
//! every [`RETRY`], and one that goes away mid-game is found again when it
//! comes back. Only an application id Discord refuses is reported, once,
//! on stderr, and then left alone.

use std::{
    fmt::Write as _,
    io::{self, Read, Write},
    sync::mpsc::{self, Receiver, RecvTimeoutError, Sender},
    time::{Duration, Instant},
};

/// How long to wait before looking for Discord again.
const RETRY: Duration = Duration::from_secs(15);
/// The least time between one activity sent and the next. Discord takes
/// five in twenty seconds and drops the rest, so changes that come faster
/// wait, and only the latest is sent.
const MIN_GAP: Duration = Duration::from_secs(4);
/// How often an activity that has not changed is sent again. Nothing says
/// when Discord has gone away but a write that fails, so this is how a
/// Discord that was restarted is noticed and told afresh.
const HEARTBEAT: Duration = Duration::from_secs(30);
/// The longest answer read. Discord's are a few kilobytes at most; a
/// length beyond this is not Discord talking.
const MAX_FRAME: usize = 1 << 20;
/// The shortest and longest a line may be, in UTF-16 units: Discord turns
/// the whole activity down otherwise.
const LINE_MIN: usize = 2;
const LINE_MAX: usize = 128;

/// The code Discord gives with a no to an application id it does not know.
/// Its others (4002, too many connections, say) may pass.
const UNKNOWN_ID: &str = "4000";

const OP_HANDSHAKE: u32 = 0;
const OP_FRAME: u32 = 1;
const OP_CLOSE: u32 = 2;
const OP_PING: u32 = 3;
const OP_PONG: u32 = 4;

/// What to show on the player's profile, under the game's name.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Activity {
    /// The first line, e.g. where the player is. Discord wants 2 to 128
    /// characters: longer is cut when it is sent, and a line shorter than
    /// two (an empty one, say) is left out.
    pub details: String,
    /// The second line, e.g. who they are playing. Empty for none.
    pub state: String,
    /// When what the elapsed clock counts from began, in seconds since the
    /// Unix epoch. `None` shows no clock.
    pub since: Option<u64>,
    /// The `https` address of the large picture, which Discord fetches
    /// itself and says nothing about if it cannot. Empty for the
    /// application's own icon.
    pub picture: String,
}

impl Activity {
    /// This as the JSON object Discord is sent.
    fn to_json(&self) -> String {
        let mut out = String::from("{");
        let mut sep = "";
        for (key, line) in [("details", &self.details), ("state", &self.state)] {
            if let Some(line) = fit(line) {
                let _ = write!(out, "{sep}\"{key}\":{}", quoted(line));
                sep = ",";
            }
        }
        if let Some(since) = self.since {
            // Discord counts in milliseconds.
            let _ = write!(
                out,
                "{sep}\"timestamps\":{{\"start\":{}}}",
                since.saturating_mul(1000)
            );
            sep = ",";
        }
        if !self.picture.is_empty() {
            let _ = write!(
                out,
                "{sep}\"assets\":{{\"large_image\":{}}}",
                quoted(&self.picture)
            );
        }
        out.push('}');
        out
    }
}

/// `line` as Discord will take it: trimmed, and cut to [`LINE_MAX`] UTF-16
/// units on a whole character. `None` if that leaves it under [`LINE_MIN`].
fn fit(line: &str) -> Option<&str> {
    let line = line.trim();
    let mut units = 0;
    let mut end = line.len();
    for (at, c) in line.char_indices() {
        if units + c.len_utf16() > LINE_MAX {
            end = at;
            break;
        }
        units += c.len_utf16();
    }
    let line = line[..end].trim_end();
    (line.encode_utf16().count() >= LINE_MIN).then_some(line)
}

/// `text` as a JSON string, quotes and all.
fn quoted(text: &str) -> String {
    let mut out = String::with_capacity(text.len() + 2);
    out.push('"');
    for c in text.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => {
                let _ = write!(out, "\\u{:04x}", c as u32);
            }
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

/// What `key` is given as in `json`, as it is written there: a string's
/// insides still escaped, or a number's digits. This is no JSON parser. It
/// takes the first `"key":` it finds at any depth, which is enough to read
/// the two or three plain fields of Discord's short answers.
fn field<'a>(json: &'a str, key: &str) -> Option<&'a str> {
    let name = format!("\"{key}\"");
    let mut from = 0;
    while let Some(at) = json[from..].find(&name) {
        let after = from + at + name.len();
        from = after;
        let Some(value) = json[after..].trim_start().strip_prefix(':') else {
            continue;
        };
        let value = value.trim_start();
        return Some(match value.strip_prefix('"') {
            Some(text) => {
                let mut end = text.len();
                let mut escaped = false;
                for (i, c) in text.char_indices() {
                    match c {
                        _ if escaped => escaped = false,
                        '\\' => escaped = true,
                        '"' => {
                            end = i;
                            break;
                        }
                        _ => {}
                    }
                }
                &text[..end]
            }
            None => {
                let end = value
                    .find(|c: char| c == ',' || c == '}' || c == ']' || c.is_whitespace())
                    .unwrap_or(value.len());
                &value[..end]
            }
        });
    }
    None
}

/// One frame: the opcode, the payload's length, the payload.
fn frame(op: u32, payload: &str) -> Vec<u8> {
    let mut out = Vec::with_capacity(8 + payload.len());
    out.extend_from_slice(&op.to_le_bytes());
    out.extend_from_slice(&(payload.len() as u32).to_le_bytes());
    out.extend_from_slice(payload.as_bytes());
    out
}

/// Writes one frame, whole, in one write.
fn send(pipe: &mut impl Write, op: u32, payload: &str) -> io::Result<()> {
    pipe.write_all(&frame(op, payload))?;
    pipe.flush()
}

/// Reads one frame: its opcode and its payload.
fn receive(pipe: &mut impl Read) -> io::Result<(u32, String)> {
    let mut head = [0u8; 8];
    pipe.read_exact(&mut head)?;
    let op = u32::from_le_bytes([head[0], head[1], head[2], head[3]]);
    let len = u32::from_le_bytes([head[4], head[5], head[6], head[7]]) as usize;
    if len > MAX_FRAME {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "a frame too long to be Discord's",
        ));
    }
    let mut body = vec![0u8; len];
    pipe.read_exact(&mut body)?;
    Ok((op, String::from_utf8_lossy(&body).into_owned()))
}

/// Reads Discord's answer to what was just sent, answering any ping that
/// comes before it. Being hung up on is an error.
fn answer<P: Read + Write>(pipe: &mut P) -> Result<String, Trouble> {
    loop {
        let (op, payload) = receive(pipe)?;
        match op {
            OP_FRAME => return Ok(payload),
            OP_PING => send(pipe, OP_PONG, &payload)?,
            OP_CLOSE => return Err(no(&payload)),
            // A pong nobody asked for, or something newer than this: skip it.
            _ => {}
        }
    }
}

/// What Discord said was wrong, from a close or an error: its code and its
/// own few words, e.g. `4000 Invalid Client ID`.
fn why(payload: &str) -> String {
    let code = field(payload, "code").unwrap_or("?");
    let message = field(payload, "message").unwrap_or("");
    // Discord's words, but never more than a line of them.
    let message: String = message
        .chars()
        .filter(|c| !c.is_control())
        .take(80)
        .collect();
    format!("{code} {message}").trim().to_string()
}

/// What a close, or an error in answer to a handshake, comes to.
fn no(payload: &str) -> Trouble {
    if field(payload, "code") == Some(UNKNOWN_ID) {
        Trouble::Refused(why(payload))
    } else {
        Trouble::Gone
    }
}

/// Whether an answer is Discord saying no.
fn is_error(payload: &str) -> bool {
    field(payload, "evt") == Some("ERROR")
}

/// What can go wrong talking to Discord.
#[derive(Debug)]
enum Trouble {
    /// The pipe failed or Discord hung up: it has gone, or was never there.
    Gone,
    /// Discord would not take the application id, in its own words.
    Refused(String),
}

impl From<io::Error> for Trouble {
    fn from(_: io::Error) -> Self {
        Trouble::Gone
    }
}

/// Where Discord is looked for. The game's is [`System`]; the tests have
/// one that plays Discord's part.
trait Dial {
    type Pipe: Read + Write;

    /// The pipe to Discord's client, if one is listening.
    fn dial(&mut self) -> Option<Self::Pipe>;
}

/// Discord's own pipe on this machine.
struct System;

#[cfg(windows)]
impl Dial for System {
    type Pipe = std::fs::File;

    fn dial(&mut self) -> Option<Self::Pipe> {
        // Discord takes the first free of ten; a second client (a test
        // build beside the real one) takes the next.
        (0..10).find_map(|i| {
            std::fs::OpenOptions::new()
                .read(true)
                .write(true)
                .open(format!(r"\\.\pipe\discord-ipc-{i}"))
                .ok()
        })
    }
}

#[cfg(unix)]
impl Dial for System {
    type Pipe = std::os::unix::net::UnixStream;

    fn dial(&mut self) -> Option<Self::Pipe> {
        use std::path::PathBuf;

        // The socket is in the runtime folder or, failing that, the temp
        // folder; a sandboxed Discord keeps it a folder further down.
        let mut folders: Vec<PathBuf> = ["XDG_RUNTIME_DIR", "TMPDIR", "TMP", "TEMP"]
            .iter()
            .filter_map(|key| std::env::var_os(key))
            .map(PathBuf::from)
            .filter(|dir| dir.is_absolute())
            .collect();
        folders.push(PathBuf::from("/tmp"));
        const UNDER: [&str; 3] = ["", "app/com.discordapp.Discord", "snap.discord"];
        folders.iter().find_map(|folder| {
            UNDER.iter().find_map(|under| {
                (0..10).find_map(|i| {
                    let path = folder.join(under).join(format!("discord-ipc-{i}"));
                    std::os::unix::net::UnixStream::connect(path).ok()
                })
            })
        })
    }
}

#[cfg(not(any(windows, unix)))]
impl Dial for System {
    type Pipe = std::io::Cursor<Vec<u8>>;

    fn dial(&mut self) -> Option<Self::Pipe> {
        None
    }
}

/// The thread's side of a [`Presence`]: what is wanted shown, and the pipe
/// it is told down.
struct Worker<D: Dial> {
    app_id: u64,
    dial: D,
    /// The pipe, once Discord has said it is ready.
    pipe: Option<D::Pipe>,
    /// What the game wants shown. `None` is nothing at all.
    want: Option<Activity>,
    /// What Discord has been told down this pipe: nothing yet, after a
    /// fresh connection.
    told: Option<Activity>,
    /// When an activity was last sent, down any pipe.
    sent_at: Option<Instant>,
    /// The soonest Discord is to be looked for again.
    dial_at: Option<Instant>,
    /// Each command's number, which Discord's answer repeats.
    nonce: u64,
    /// Discord would not take the application id: there is no use asking
    /// again.
    refused: bool,
    /// Discord has turned an activity down and that has been said once.
    complained: bool,
}

impl<D: Dial> Worker<D> {
    fn new(app_id: u64, dial: D) -> Self {
        Self {
            app_id,
            dial,
            pipe: None,
            want: None,
            told: None,
            sent_at: None,
            dial_at: None,
            nonce: 0,
            refused: false,
            complained: false,
        }
    }

    /// Does whatever is due at `now`: finds Discord, tells it what is
    /// wanted, or hangs up. Says how long until something is next due;
    /// `None` if nothing is until the game asks for something else.
    fn step(&mut self, now: Instant) -> Option<Duration> {
        let Some(want) = self.want.clone() else {
            // Nothing to show: hanging up takes the game off the profile.
            self.pipe = None;
            self.told = None;
            return None;
        };
        if self.refused {
            return None;
        }
        if self.pipe.is_none() {
            if let Some(at) = self.dial_at
                && now < at
            {
                return Some(at - now);
            }
            match self.connect() {
                Ok(pipe) => {
                    self.pipe = Some(pipe);
                    self.told = None;
                }
                Err(Trouble::Refused(why)) => {
                    eprintln!(
                        "Discord would not take application id {} ({why}): \
                         nothing will be shown there",
                        self.app_id
                    );
                    self.refused = true;
                    return None;
                }
                Err(Trouble::Gone) => {
                    self.dial_at = Some(now + RETRY);
                    return Some(RETRY);
                }
            }
        }
        // A change waits out the least gap; the same thing again waits for
        // the heartbeat.
        let changed = self.told.as_ref() != Some(&want);
        let gap = if changed { MIN_GAP } else { HEARTBEAT };
        if let Some(at) = self.sent_at
            && now < at + gap
        {
            return Some(at + gap - now);
        }
        match self.tell(&want) {
            Ok(()) => {
                self.told = Some(want);
                self.sent_at = Some(now);
                Some(HEARTBEAT)
            }
            Err(_) => {
                // Discord has gone. Look for it again in a while.
                self.pipe = None;
                self.told = None;
                self.dial_at = Some(now + RETRY);
                Some(RETRY)
            }
        }
    }

    /// Finds Discord and shakes hands with it.
    fn connect(&mut self) -> Result<D::Pipe, Trouble> {
        let mut pipe = self.dial.dial().ok_or(Trouble::Gone)?;
        let hello = format!("{{\"v\":1,\"client_id\":\"{}\"}}", self.app_id);
        send(&mut pipe, OP_HANDSHAKE, &hello)?;
        let ready = answer(&mut pipe)?;
        if is_error(&ready) {
            return Err(no(&ready));
        }
        Ok(pipe)
    }

    /// Sets the activity, and hears Discord out.
    fn tell(&mut self, activity: &Activity) -> Result<(), Trouble> {
        let pipe = self.pipe.as_mut().ok_or(Trouble::Gone)?;
        self.nonce += 1;
        let command = format!(
            "{{\"cmd\":\"SET_ACTIVITY\",\"args\":{{\"pid\":{},\"activity\":{}}},\"nonce\":\"{}\"}}",
            std::process::id(),
            activity.to_json(),
            self.nonce
        );
        send(pipe, OP_FRAME, &command)?;
        let reply = answer(pipe)?;
        if is_error(&reply) && !std::mem::replace(&mut self.complained, true) {
            eprintln!("Discord turned the activity down ({})", why(&reply));
        }
        Ok(())
    }

    /// Runs until the [`Presence`] that feeds `asks` is dropped, which
    /// hangs up.
    fn run(mut self, asks: Receiver<Option<Activity>>) {
        loop {
            let asked = match self.step(Instant::now()) {
                Some(wait) => match asks.recv_timeout(wait) {
                    Ok(asked) => Some(asked),
                    Err(RecvTimeoutError::Timeout) => None,
                    Err(RecvTimeoutError::Disconnected) => return,
                },
                None => match asks.recv() {
                    Ok(asked) => Some(asked),
                    Err(_) => return,
                },
            };
            if let Some(mut latest) = asked {
                // Only the last of several asked for at once matters.
                while let Ok(newer) = asks.try_recv() {
                    latest = newer;
                }
                self.want = latest;
            }
        }
    }
}

/// The link to Discord. The default one is off: it does nothing and costs
/// nothing, which is what tests and the headless modes get.
#[derive(Debug, Default)]
pub struct Presence {
    /// What was last asked to be shown.
    shown: Option<Activity>,
    /// The way to the thread that tells Discord, if this was opened.
    asks: Option<Sender<Option<Activity>>>,
}

impl Presence {
    /// Starts telling Discord about the application `app_id` (the id the
    /// Discord developer portal gives it). Never blocks and never fails: if
    /// Discord is not running, or goes away, it is looked for again every
    /// so often on a thread of its own.
    pub fn open(app_id: u64) -> Self {
        Self::open_with(app_id, System)
    }

    fn open_with<D: Dial + Send + 'static>(app_id: u64, dial: D) -> Self
    where
        D::Pipe: Send,
    {
        let (tx, rx) = mpsc::channel();
        let started = std::thread::Builder::new()
            .name("discord".to_string())
            .spawn(move || Worker::new(app_id, dial).run(rx));
        Self {
            shown: None,
            // With no thread to be had this is simply off.
            asks: started.is_ok().then_some(tx),
        }
    }

    /// Whether this was opened, as opposed to the default, which is off.
    pub fn is_live(&self) -> bool {
        self.asks.is_some()
    }

    /// Shows `activity`, in place of whatever was shown. Cheap to call
    /// with the same thing again: only a change is sent.
    pub fn show(&mut self, activity: &Activity) {
        if self.shown.as_ref() == Some(activity) {
            return;
        }
        self.shown = Some(activity.clone());
        self.ask();
    }

    /// Shows nothing: the game drops off the player's profile until the
    /// next [`Presence::show`].
    pub fn clear(&mut self) {
        if self.shown.take().is_some() {
            self.ask();
        }
    }

    /// What was last asked to be shown, if anything is. This is what the
    /// game asked for, whether or not there is a Discord to show it.
    pub fn shown(&self) -> Option<&Activity> {
        self.shown.as_ref()
    }

    fn ask(&mut self) {
        if let Some(asks) = &self.asks
            && asks.send(self.shown.clone()).is_err()
        {
            // The thread is gone, and so is the link.
            self.asks = None;
        }
    }
}

#[cfg(test)]
mod tests {
    use std::{
        collections::VecDeque,
        sync::{
            Arc, Mutex,
            atomic::{AtomicBool, AtomicUsize, Ordering},
        },
    };

    use super::*;

    /// A made-up application id.
    const APP: u64 = 123_456_789_012_345_678;

    /// Both ends of a pretend pipe, as the test sees them.
    #[derive(Clone, Default)]
    struct Wire {
        /// Everything the worker has written, on every pipe.
        written: Arc<Mutex<Vec<u8>>>,
        /// What Discord has to say, waiting to be read.
        replies: Arc<Mutex<VecDeque<u8>>>,
        /// Writes fail: Discord has gone.
        broken: Arc<AtomicBool>,
        /// Whether Discord is there to be dialled at all.
        there: Arc<AtomicBool>,
        dials: Arc<AtomicUsize>,
        /// Pipes open now.
        open: Arc<AtomicUsize>,
    }

    impl Wire {
        fn up() -> Self {
            let wire = Self::default();
            wire.there.store(true, Ordering::SeqCst);
            wire
        }

        fn reply(&self, op: u32, payload: &str) {
            self.replies.lock().unwrap().extend(frame(op, payload));
        }

        fn ready(&self) {
            self.reply(
                OP_FRAME,
                r#"{"cmd":"DISPATCH","evt":"READY","data":{"v":1}}"#,
            );
        }

        fn ok(&self) {
            self.reply(OP_FRAME, r#"{"cmd":"SET_ACTIVITY","evt":null,"nonce":"1"}"#);
        }

        /// The frames written since this was last asked.
        fn take(&self) -> Vec<(u32, String)> {
            let bytes = std::mem::take(&mut *self.written.lock().unwrap());
            let mut frames = Vec::new();
            let mut rest = bytes.as_slice();
            while !rest.is_empty() {
                let (op, payload) = receive(&mut rest).expect("whole frames only");
                frames.push((op, payload));
            }
            frames
        }

        fn dials(&self) -> usize {
            self.dials.load(Ordering::SeqCst)
        }

        fn open(&self) -> usize {
            self.open.load(Ordering::SeqCst)
        }
    }

    struct FakePipe(Wire);

    impl Read for FakePipe {
        fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
            // Nothing waiting reads as the end: Discord hung up.
            let mut replies = self.0.replies.lock().unwrap();
            let n = buf.len().min(replies.len());
            for slot in &mut buf[..n] {
                *slot = replies.pop_front().unwrap();
            }
            Ok(n)
        }
    }

    impl Write for FakePipe {
        fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
            if self.0.broken.load(Ordering::SeqCst) {
                return Err(io::ErrorKind::BrokenPipe.into());
            }
            self.0.written.lock().unwrap().extend_from_slice(buf);
            Ok(buf.len())
        }

        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
    }

    impl Drop for FakePipe {
        fn drop(&mut self) {
            self.0.open.fetch_sub(1, Ordering::SeqCst);
        }
    }

    impl Dial for Wire {
        type Pipe = FakePipe;

        fn dial(&mut self) -> Option<FakePipe> {
            self.dials.fetch_add(1, Ordering::SeqCst);
            if !self.there.load(Ordering::SeqCst) {
                return None;
            }
            self.open.fetch_add(1, Ordering::SeqCst);
            Some(FakePipe(self.clone()))
        }
    }

    fn act(details: &str, state: &str) -> Activity {
        Activity {
            details: details.to_string(),
            state: state.to_string(),
            ..Activity::default()
        }
    }

    /// A worker with Discord up and `want` wanted, and its wire.
    fn worker(want: Activity) -> (Worker<Wire>, Wire) {
        let wire = Wire::up();
        let mut worker = Worker::new(APP, wire.clone());
        worker.want = Some(want);
        (worker, wire)
    }

    #[test]
    fn a_frame_is_an_opcode_a_length_and_the_payload() {
        assert_eq!(
            frame(1, "{}"),
            [1, 0, 0, 0, 2, 0, 0, 0, b'{', b'}'],
            "both numbers little-endian"
        );
        let bytes = frame(OP_PING, "héllo");
        assert_eq!(bytes[4], 6, "the length is in bytes, not characters");
        let (op, payload) = receive(&mut bytes.as_slice()).unwrap();
        assert_eq!((op, payload.as_str()), (OP_PING, "héllo"));
    }

    #[test]
    fn a_frame_too_long_or_cut_short_is_an_error() {
        let mut long = Vec::new();
        long.extend_from_slice(&OP_FRAME.to_le_bytes());
        long.extend_from_slice(&(MAX_FRAME as u32 + 1).to_le_bytes());
        assert!(receive(&mut long.as_slice()).is_err());
        let whole = frame(OP_FRAME, "{\"a\":1}");
        for cut in 0..whole.len() {
            assert!(receive(&mut &whole[..cut]).is_err(), "cut at {cut}");
        }
    }

    #[test]
    fn text_is_quoted_as_json() {
        assert_eq!(quoted("plain"), r#""plain""#);
        assert_eq!(quoted(r#"a "b" \c"#), r#""a \"b\" \\c""#);
        assert_eq!(quoted("a\nb\tc\rd"), r#""a\nb\tc\rd""#);
        assert_eq!(quoted("\u{1}\u{1f}"), r#""\u0001\u001f""#);
        assert_eq!(quoted("größe 火"), "\"größe 火\"", "the rest goes as it is");
    }

    #[test]
    fn an_activity_is_its_lines_and_its_clock() {
        let mut a = act("Layer 2: Floor 3/5", "Lv. 4 Human Barbarian");
        assert_eq!(
            a.to_json(),
            r#"{"details":"Layer 2: Floor 3/5","state":"Lv. 4 Human Barbarian"}"#
        );
        a.since = Some(1_700_000_000);
        assert_eq!(
            a.to_json(),
            r#"{"details":"Layer 2: Floor 3/5","state":"Lv. 4 Human Barbarian","timestamps":{"start":1700000000000}}"#,
            "the clock goes in milliseconds"
        );
        a.state.clear();
        assert_eq!(
            a.to_json(),
            r#"{"details":"Layer 2: Floor 3/5","timestamps":{"start":1700000000000}}"#,
            "an empty line is left out"
        );
        assert_eq!(act("", "").to_json(), "{}");
        assert_eq!(
            Activity {
                since: Some(7),
                ..Activity::default()
            }
            .to_json(),
            r#"{"timestamps":{"start":7000}}"#
        );
        assert_eq!(
            act(r#"The "Deep""#, "").to_json(),
            r#"{"details":"The \"Deep\""}"#
        );
        a.picture = "https://example.com/a.png".to_string();
        assert_eq!(
            a.to_json(),
            r#"{"details":"Layer 2: Floor 3/5","timestamps":{"start":1700000000000},"assets":{"large_image":"https://example.com/a.png"}}"#
        );
        a = Activity {
            picture: a.picture,
            ..Activity::default()
        };
        assert_eq!(
            a.to_json(),
            r#"{"assets":{"large_image":"https://example.com/a.png"}}"#
        );
    }

    #[test]
    fn lines_are_cut_to_what_discord_takes() {
        assert_eq!(fit(""), None);
        assert_eq!(fit("a"), None, "one character is too few");
        assert_eq!(fit("  a  "), None, "spaces do not make up the number");
        assert_eq!(fit("ab"), Some("ab"));
        assert_eq!(fit("  ab  "), Some("ab"));
        let long = "x".repeat(300);
        assert_eq!(fit(&long).unwrap().len(), LINE_MAX);
        // Counted as Discord counts: two units to a character outside the
        // first plane, and never half of one.
        let wide = "𝔻".repeat(100);
        let cut = fit(&wide).unwrap();
        assert_eq!(cut.encode_utf16().count(), LINE_MAX);
        assert_eq!(cut.chars().count(), LINE_MAX / 2);
        let odd = format!("a{}", "𝔻".repeat(100));
        assert_eq!(fit(&odd).unwrap().encode_utf16().count(), LINE_MAX - 1);
        assert_eq!(fit("𝔻"), Some("𝔻"), "one such character is two units");
        // A cut that lands after a space does not leave it trailing.
        let spaced = format!("{} tail", "y".repeat(LINE_MAX - 1));
        assert_eq!(fit(&spaced).unwrap(), "y".repeat(LINE_MAX - 1));
    }

    #[test]
    fn fields_are_read_out_of_discord_s_answers() {
        let close = r#"{"code":4000,"message":"Invalid Client ID"}"#;
        assert_eq!(field(close, "code"), Some("4000"));
        assert_eq!(field(close, "message"), Some("Invalid Client ID"));
        assert_eq!(field(close, "evt"), None);
        assert_eq!(why(close), "4000 Invalid Client ID");
        let spaced = "{ \"evt\" : \"ERROR\" , \"data\" : { \"code\" : 4002 } }";
        assert_eq!(field(spaced, "evt"), Some("ERROR"));
        assert_eq!(field(spaced, "code"), Some("4002"));
        assert!(is_error(spaced));
        assert!(!is_error(r#"{"cmd":"SET_ACTIVITY","evt":null}"#));
        assert!(!is_error(r#"{"cmd":"DISPATCH","evt":"READY"}"#));
        // A name that turns up inside a string is still escaped there, so
        // it is not taken for the field.
        let tricky = r#"{"data":{"name":"\"evt\":\"ERROR\""},"evt":null}"#;
        assert_eq!(field(tricky, "evt"), Some("null"));
        assert_eq!(
            field(r#"{"message":"a \"b\" c"}"#, "message"),
            Some(r#"a \"b\" c"#)
        );
        assert_eq!(field(r#"{"message":"cut off"#, "message"), Some("cut off"));
        assert_eq!(field("", "code"), None);
        assert_eq!(why("{}"), "?");
        let noisy = format!(r#"{{"code":1,"message":"{}"}}"#, "z".repeat(500));
        assert!(why(&noisy).len() < 100, "never more than a line");
    }

    #[test]
    fn it_shakes_hands_then_sets_the_activity() {
        let (mut worker, wire) = worker(act("In the town", "Lv. 1 Human Mage"));
        wire.ready();
        wire.ok();
        let t0 = Instant::now();
        assert_eq!(worker.step(t0), Some(HEARTBEAT));
        let frames = wire.take();
        assert_eq!(frames.len(), 2, "{frames:?}");
        assert_eq!(
            frames[0],
            (OP_HANDSHAKE, format!(r#"{{"v":1,"client_id":"{APP}"}}"#))
        );
        assert_eq!(
            frames[1],
            (
                OP_FRAME,
                format!(
                    r#"{{"cmd":"SET_ACTIVITY","args":{{"pid":{},"activity":{{"details":"In the town","state":"Lv. 1 Human Mage"}}}},"nonce":"1"}}"#,
                    std::process::id()
                )
            )
        );
        assert_eq!(wire.dials(), 1);
        assert_eq!(wire.open(), 1);
    }

    #[test]
    fn with_no_discord_it_looks_again_only_every_so_often() {
        let wire = Wire::default();
        let mut worker = Worker::new(APP, wire.clone());
        let t0 = Instant::now();
        // Nothing wanted: nothing is even looked for.
        assert_eq!(worker.step(t0), None);
        assert_eq!(wire.dials(), 0);
        worker.want = Some(act("In the town", ""));
        assert_eq!(worker.step(t0), Some(RETRY));
        assert_eq!(wire.dials(), 1);
        assert_eq!(
            worker.step(t0 + Duration::from_secs(5)),
            Some(RETRY - Duration::from_secs(5))
        );
        assert_eq!(wire.dials(), 1, "not before its time");
        assert_eq!(worker.step(t0 + RETRY), Some(RETRY));
        assert_eq!(wire.dials(), 2);
        assert!(wire.take().is_empty());
        // Discord is started: the next look finds it.
        wire.there.store(true, Ordering::SeqCst);
        wire.ready();
        wire.ok();
        assert_eq!(worker.step(t0 + RETRY * 2), Some(HEARTBEAT));
        assert_eq!(wire.take().len(), 2);
    }

    #[test]
    fn changes_wait_out_the_gap_and_only_the_latest_is_sent() {
        let (mut worker, wire) = worker(act("Floor 1", ""));
        wire.ready();
        wire.ok();
        let t0 = Instant::now();
        worker.step(t0);
        wire.take();
        worker.want = Some(act("Floor 2", ""));
        let second = Duration::from_secs(1);
        assert_eq!(worker.step(t0 + second), Some(MIN_GAP - second));
        worker.want = Some(act("Floor 3", ""));
        assert_eq!(worker.step(t0 + second * 2), Some(MIN_GAP - second * 2));
        assert!(wire.take().is_empty(), "held back");
        wire.ok();
        assert_eq!(worker.step(t0 + MIN_GAP), Some(HEARTBEAT));
        let frames = wire.take();
        assert_eq!(frames.len(), 1, "{frames:?}");
        assert!(frames[0].1.contains(r#""details":"Floor 3""#), "{frames:?}");
        assert!(frames[0].1.contains(r#""nonce":"2""#), "{frames:?}");
        assert_eq!(wire.dials(), 1, "all down the one pipe");
    }

    #[test]
    fn the_same_thing_is_said_again_only_at_the_heartbeat() {
        let (mut worker, wire) = worker(act("Floor 1", ""));
        wire.ready();
        wire.ok();
        let t0 = Instant::now();
        worker.step(t0);
        wire.take();
        assert_eq!(worker.step(t0 + MIN_GAP), Some(HEARTBEAT - MIN_GAP));
        assert!(wire.take().is_empty());
        wire.ok();
        assert_eq!(worker.step(t0 + HEARTBEAT), Some(HEARTBEAT));
        let frames = wire.take();
        assert_eq!(frames.len(), 1);
        assert!(frames[0].1.contains(r#""details":"Floor 1""#));
    }

    #[test]
    fn a_discord_that_goes_away_is_found_again_and_told_afresh() {
        let (mut worker, wire) = worker(act("Floor 1", ""));
        wire.ready();
        wire.ok();
        let t0 = Instant::now();
        worker.step(t0);
        wire.take();
        // Discord is closed: the heartbeat's write fails.
        wire.broken.store(true, Ordering::SeqCst);
        wire.there.store(false, Ordering::SeqCst);
        assert_eq!(worker.step(t0 + HEARTBEAT), Some(RETRY));
        assert_eq!(wire.open(), 0, "the dead pipe is let go");
        assert_eq!(worker.step(t0 + HEARTBEAT + RETRY), Some(RETRY));
        // And started again.
        wire.broken.store(false, Ordering::SeqCst);
        wire.there.store(true, Ordering::SeqCst);
        wire.ready();
        wire.ok();
        assert_eq!(worker.step(t0 + HEARTBEAT + RETRY * 2), Some(HEARTBEAT));
        let frames = wire.take();
        assert_eq!(frames.len(), 2, "{frames:?}");
        assert_eq!(frames[0].0, OP_HANDSHAKE);
        assert!(frames[1].1.contains(r#""details":"Floor 1""#));
        assert_eq!(wire.open(), 1);
    }

    #[test]
    fn a_discord_that_stops_answering_is_let_go_too() {
        let (mut worker, wire) = worker(act("Floor 1", ""));
        wire.ready();
        // No answer to the activity: the read comes to the end.
        let t0 = Instant::now();
        assert_eq!(worker.step(t0), Some(RETRY));
        assert_eq!(wire.open(), 0);
        // Half a handshake is no better.
        wire.take();
        wire.replies.lock().unwrap().extend([1, 0, 0]);
        assert_eq!(worker.step(t0 + RETRY), Some(RETRY));
        assert_eq!(wire.open(), 0);
    }

    #[test]
    fn nothing_to_show_hangs_up_and_something_dials_again() {
        let (mut worker, wire) = worker(act("Floor 1", ""));
        wire.ready();
        wire.ok();
        let t0 = Instant::now();
        worker.step(t0);
        assert_eq!(wire.open(), 1);
        wire.take();
        worker.want = None;
        assert_eq!(worker.step(t0 + Duration::from_secs(1)), None);
        assert_eq!(wire.open(), 0, "hung up, which clears the profile");
        assert!(wire.take().is_empty());
        // Shown again a moment later: a new pipe, and the gap still kept.
        worker.want = Some(act("Floor 1", ""));
        wire.ready();
        let soon = t0 + Duration::from_secs(2);
        assert_eq!(worker.step(soon), Some(MIN_GAP - Duration::from_secs(2)));
        assert_eq!(wire.take().len(), 1, "the handshake alone");
        wire.ok();
        assert_eq!(worker.step(t0 + MIN_GAP), Some(HEARTBEAT));
        assert_eq!(wire.take().len(), 1);
        assert_eq!(wire.dials(), 2);
    }

    #[test]
    fn an_id_discord_refuses_is_never_tried_again() {
        let (mut worker, wire) = worker(act("Floor 1", ""));
        wire.reply(OP_CLOSE, r#"{"code":4000,"message":"Invalid Client ID"}"#);
        let t0 = Instant::now();
        assert_eq!(worker.step(t0), None);
        assert!(worker.refused);
        assert_eq!(wire.open(), 0);
        wire.take();
        worker.want = Some(act("Floor 2", ""));
        assert_eq!(worker.step(t0 + RETRY * 10), None);
        assert_eq!(wire.dials(), 1);
        assert!(wire.take().is_empty());
    }

    #[test]
    fn a_no_that_may_pass_is_asked_again() {
        let (mut worker, wire) = worker(act("Floor 1", ""));
        wire.reply(OP_CLOSE, r#"{"code":4002,"message":"Rate limited"}"#);
        let t0 = Instant::now();
        assert_eq!(worker.step(t0), Some(RETRY));
        assert_eq!(wire.open(), 0);
        wire.ready();
        wire.ok();
        assert_eq!(worker.step(t0 + RETRY), Some(HEARTBEAT));
        assert_eq!(wire.open(), 1);
    }

    #[test]
    fn an_error_for_a_handshake_is_a_refusal_as_well() {
        let (mut worker, wire) = worker(act("Floor 1", ""));
        wire.reply(
            OP_FRAME,
            r#"{"cmd":"DISPATCH","evt":"ERROR","data":{"code":4000,"message":"Invalid Client ID"}}"#,
        );
        assert_eq!(worker.step(Instant::now()), None);
        assert!(worker.refused);
    }

    #[test]
    fn an_activity_turned_down_keeps_the_pipe() {
        let (mut worker, wire) = worker(act("Floor 1", ""));
        wire.ready();
        wire.reply(
            OP_FRAME,
            r#"{"cmd":"SET_ACTIVITY","evt":"ERROR","data":{"code":4000,"message":"bad"},"nonce":"1"}"#,
        );
        let t0 = Instant::now();
        assert_eq!(worker.step(t0), Some(HEARTBEAT));
        assert!(worker.complained);
        assert_eq!(wire.open(), 1);
        // Not said over and over, and the next one still goes.
        worker.want = Some(act("Floor 2", ""));
        wire.ok();
        assert_eq!(worker.step(t0 + MIN_GAP), Some(HEARTBEAT));
        assert_eq!(wire.dials(), 1);
    }

    #[test]
    fn a_ping_is_answered_on_the_way_to_the_answer() {
        let (mut worker, wire) = worker(act("Floor 1", ""));
        wire.ready();
        wire.reply(OP_PING, r#"{"n":7}"#);
        wire.reply(9, "{}");
        wire.ok();
        assert_eq!(worker.step(Instant::now()), Some(HEARTBEAT));
        let frames = wire.take();
        assert_eq!(frames.len(), 3, "{frames:?}");
        assert_eq!(frames[2], (OP_PONG, r#"{"n":7}"#.to_string()));
    }

    #[test]
    fn a_hang_up_mid_game_is_looked_into_later() {
        let (mut worker, wire) = worker(act("Floor 1", ""));
        wire.ready();
        wire.reply(OP_CLOSE, r#"{"code":1000,"message":"bye"}"#);
        let t0 = Instant::now();
        assert_eq!(worker.step(t0), Some(RETRY));
        assert!(!worker.refused, "only a refused handshake is for good");
        assert_eq!(wire.open(), 0);
    }

    #[test]
    fn the_default_is_off_and_still_knows_what_was_asked() {
        let mut presence = Presence::default();
        assert!(!presence.is_live());
        assert_eq!(presence.shown(), None);
        let a = act("In the town", "Lv. 1 Human Mage");
        presence.show(&a);
        assert_eq!(presence.shown(), Some(&a));
        presence.clear();
        assert_eq!(presence.shown(), None);
        presence.clear();
        assert!(!presence.is_live());
    }

    /// Waits for `done`, for as long as a slow machine might need.
    fn wait_for(what: &str, done: impl Fn() -> bool) {
        let until = Instant::now() + Duration::from_secs(10);
        while !done() {
            assert!(Instant::now() < until, "timed out waiting for {what}");
            std::thread::sleep(Duration::from_millis(2));
        }
    }

    #[test]
    fn an_open_one_tells_discord_from_its_own_thread() {
        let wire = Wire::up();
        wire.ready();
        wire.ok();
        let mut presence = Presence::open_with(APP, wire.clone());
        assert!(presence.is_live());
        assert_eq!(wire.dials(), 0, "nothing is looked for until asked");
        let a = act("In the town", "Lv. 1 Human Mage");
        presence.show(&a);
        presence.show(&a);
        wait_for("the activity", || {
            wire.written
                .lock()
                .unwrap()
                .windows(8)
                .filter(|w| w[..4] == [1, 0, 0, 0])
                .count()
                > 0
                && wire.replies.lock().unwrap().is_empty()
        });
        let frames = wire.take();
        assert_eq!(frames.len(), 2, "{frames:?}");
        assert_eq!(frames[0].0, OP_HANDSHAKE);
        assert!(frames[1].1.contains(r#""details":"In the town""#));
        assert_eq!(presence.shown(), Some(&a));
        // Clearing hangs up.
        presence.clear();
        wait_for("the hang-up", || wire.open() == 0);
        assert_eq!(presence.shown(), None);
        assert!(presence.is_live(), "off the profile, not shut");
    }

    #[test]
    fn dropping_it_hangs_up() {
        let wire = Wire::up();
        wire.ready();
        wire.ok();
        let mut presence = Presence::open_with(APP, wire.clone());
        presence.show(&act("In the town", ""));
        wait_for("the pipe", || {
            wire.open() == 1 && wire.replies.lock().unwrap().is_empty()
        });
        drop(presence);
        wait_for("the hang-up", || wire.open() == 0);
    }
}
