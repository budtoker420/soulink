//! Sound output. The game renders its sounds up front into [`Clip`]s and
//! asks [`Audio`] to play them; the [`Mixer`] runs on the device's own audio
//! thread.
//!
//! The game thread talks to the audio thread through a bounded channel of
//! commands: sounds to play, beds to steer, the master gain. Sending never blocks: if the channel is full the sound is
//! dropped. The audio callback drains it with `try_recv`, which never waits,
//! and the mixer allocates nothing once built. Clips are shared through
//! `Arc`s that the game also holds, so the audio thread never frees samples.
//!
//! A stream stays on the device it was opened on, so one whose device is
//! unplugged, or is no longer the default, is let go and another opened in
//! its place ([`Audio::mend`]).
//!
//! Audio fails soft: with no output device, or one that will not open, an
//! [`Audio`] is silent and every call on it does nothing, until there is
//! one. Headless runs and tests simply never open one.

mod mixer;
mod reverb;

use std::{
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
        mpsc::{Receiver, SyncSender, TrySendError, channel, sync_channel},
    },
    time::Duration,
};

use cpal::{
    ErrorKind,
    traits::{DeviceTrait, HostTrait, StreamTrait},
};

pub use mixer::{BEDS, BLOCK, Clip, MASTER, MAX_VOICES, Meter, Mixer, Play, soft_clip};

/// Play commands that can wait for the audio thread at once.
const QUEUE: usize = 256;

/// How long to wait before each try at opening a device when there is none:
/// the system takes a moment to settle on the next after one is lost.
const REOPEN: Duration = Duration::from_millis(500);

/// What the game asks of the audio thread.
#[derive(Debug)]
enum Command {
    Play(Clip, Play),
    Bed(usize, Option<Clip>, Play),
    Master(f32),
}

/// The live output: a stream on the default device and the way to feed it.
struct Live {
    tx: SyncSender<Command>,
    rate: u32,
    /// Set by the stream when it has lost its device.
    lost: Arc<AtomicBool>,
    /// Kept alive for as long as sound should play. A test has none.
    _stream: Option<cpal::Stream>,
}

/// A handle to the sound output, or a silent stand-in for one.
pub struct Audio {
    live: Option<Live>,
    /// Where the next output comes from, while a thread looks for a device.
    next: Option<Receiver<Live>>,
    /// The master gain last set, which the next output starts at.
    master: f32,
    /// Opens an output: [`open_default`], but in tests.
    opener: fn() -> Result<Live, String>,
}

impl Default for Audio {
    fn default() -> Self {
        Self {
            live: None,
            next: None,
            master: MASTER,
            opener: open_default,
        }
    }
}

impl std::fmt::Debug for Audio {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Audio")
            .field("rate", &self.live.as_ref().map(|l| l.rate))
            .finish()
    }
}

impl Audio {
    /// An output that plays nothing.
    pub fn silent() -> Self {
        Self::default()
    }

    /// Opens the default output device. If there is none or it will not
    /// open it says why on stderr, and is silent until there is one that
    /// will (see [`Audio::mend`]).
    pub fn open() -> Self {
        Self::open_by(open_default)
    }

    fn open_by(opener: fn() -> Result<Live, String>) -> Self {
        let mut audio = Self {
            opener,
            ..Self::default()
        };
        match opener() {
            Ok(live) => audio.live = Some(live),
            Err(why) => {
                eprintln!("sound is off: {why}");
                audio.look(None);
            }
        }
        audio
    }

    /// Looks for another device if the one in use has been lost, and takes
    /// one up once there is one. Never blocks; call it every so often. What
    /// was sounding is cut off and the beds are to be steered afresh.
    pub fn mend(&mut self) {
        let lost = |live: &mut Live| live.lost.load(Ordering::Relaxed);
        if let Some(old) = self.live.take_if(lost) {
            self.look(Some(old));
        }
        if let Some(live) = self.next.as_ref().and_then(|next| next.try_recv().ok()) {
            self.live = Some(live);
            self.next = None;
            self.send(Command::Master(self.master));
        }
    }

    /// Lets `old` go and has a thread try for another until it gets one.
    fn look(&mut self, old: Option<Live>) {
        let opener = self.opener;
        let (tx, rx) = channel();
        std::thread::spawn(move || {
            // Here, since closing a stream waits for its thread.
            drop(old);
            loop {
                std::thread::sleep(REOPEN);
                if let Ok(live) = opener() {
                    let _ = tx.send(live);
                    return;
                }
            }
        });
        self.next = Some(rx);
    }

    /// Whether sound is really going out.
    pub fn is_live(&self) -> bool {
        self.live.is_some()
    }

    /// The device's sample rate, when live.
    pub fn device_rate(&self) -> Option<u32> {
        self.live.as_ref().map(|l| l.rate)
    }

    /// Plays `clip` as `p` says. Never blocks; dropped if the queue is full
    /// or the output is silent.
    pub fn play(&self, clip: &Clip, p: Play) {
        self.send(Command::Play(clip.clone(), p));
    }

    /// Steers the bed in `slot` (see [`Mixer::bed`]): `clip` goes round
    /// and round there as `p` says, or the slot fades out for `None`. Never
    /// blocks; dropped if the queue is full, so say it again now and then.
    pub fn bed(&self, slot: usize, clip: Option<&Clip>, p: Play) {
        self.send(Command::Bed(slot, clip.cloned(), p));
    }

    /// Sets the master gain (default 1).
    pub fn set_master(&mut self, gain: f32) {
        self.master = gain;
        self.send(Command::Master(gain));
    }

    fn send(&self, cmd: Command) {
        if let Some(live) = &self.live {
            match live.tx.try_send(cmd) {
                Ok(()) | Err(TrySendError::Full(_)) | Err(TrySendError::Disconnected(_)) => {}
            }
        }
    }
}

fn open_default() -> Result<Live, String> {
    let host = cpal::default_host();
    let device = host
        .default_output_device()
        .ok_or_else(|| "no output device".to_string())?;
    let supported = device
        .default_output_config()
        .map_err(|e| format!("no usable output format: {e}"))?;
    let config = supported.config();
    let rate = config.sample_rate;
    let (tx, rx) = sync_channel(QUEUE);
    let mixer = Mixer::new(rate);
    let lost = Arc::new(AtomicBool::new(false));
    let told = lost.clone();
    use cpal::SampleFormat as F;
    let stream = match supported.sample_format() {
        F::F32 => build::<f32>(&device, &config, mixer, rx, told),
        F::F64 => build::<f64>(&device, &config, mixer, rx, told),
        F::I16 => build::<i16>(&device, &config, mixer, rx, told),
        F::I32 => build::<i32>(&device, &config, mixer, rx, told),
        F::U16 => build::<u16>(&device, &config, mixer, rx, told),
        F::I8 => build::<i8>(&device, &config, mixer, rx, told),
        F::U8 => build::<u8>(&device, &config, mixer, rx, told),
        other => return Err(format!("unsupported sample format {other}")),
    }
    .map_err(|e| format!("could not open the output stream: {e}"))?;
    stream
        .play()
        .map_err(|e| format!("could not start the output stream: {e}"))?;
    Ok(Live {
        tx,
        rate,
        lost,
        _stream: Some(stream),
    })
}

/// Builds the output stream for samples of type `T`. The callback is the
/// audio thread's whole job: take new commands, mix, convert.
fn build<T>(
    device: &cpal::Device,
    config: &cpal::StreamConfig,
    mut mixer: Mixer,
    rx: Receiver<Command>,
    lost: Arc<AtomicBool>,
) -> Result<cpal::Stream, cpal::Error>
where
    T: cpal::SizedSample + cpal::FromSample<f32>,
{
    let channels = usize::from(config.channels).max(1);
    let mut scratch = vec![0.0f32; BLOCK * 2];
    device.build_output_stream::<T, _, _>(
        *config,
        move |data: &mut [T], _info| {
            // Bounded: the queue holds at most QUEUE commands.
            for _ in 0..QUEUE {
                match rx.try_recv() {
                    Ok(Command::Play(clip, p)) => mixer.play(clip, p),
                    Ok(Command::Bed(slot, clip, p)) => mixer.bed(slot, clip, p),
                    Ok(Command::Master(g)) => mixer.set_master(g),
                    Err(_) => break,
                }
            }
            for chunk in data.chunks_mut(BLOCK * channels) {
                let frames = chunk.len() / channels;
                let mixed = &mut scratch[..frames * 2];
                mixer.render(mixed);
                for (frame, out) in chunk.chunks_mut(channels).enumerate() {
                    let (l, r) = (mixed[2 * frame], mixed[2 * frame + 1]);
                    write_frame(out, l, r);
                }
            }
        },
        move |err| {
            if loses_device(err.kind()) {
                lost.store(true, Ordering::Relaxed);
            }
        },
        None,
    )
}

/// Whether a stream that reports `kind` is done for. The rest are hiccups,
/// or a stream that has moved to another device by itself.
fn loses_device(kind: ErrorKind) -> bool {
    !matches!(
        kind,
        ErrorKind::Xrun | ErrorKind::RealtimeDenied | ErrorKind::DeviceChanged
    )
}

/// Writes one stereo frame into a device frame of any channel count: mono
/// gets the average, extra channels get silence.
fn write_frame<T>(out: &mut [T], l: f32, r: f32)
where
    T: cpal::SizedSample + cpal::FromSample<f32>,
{
    match out.len() {
        0 => {}
        1 => out[0] = T::from_sample(0.5 * (l + r)),
        _ => {
            out[0] = T::from_sample(l);
            out[1] = T::from_sample(r);
            for c in &mut out[2..] {
                *c = T::EQUILIBRIUM;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use cpal::Sample;

    #[test]
    fn a_silent_output_takes_everything_and_does_nothing() {
        let mut audio = Audio::silent();
        assert!(!audio.is_live());
        assert_eq!(audio.device_rate(), None);
        let clip = Clip::new(vec![0.5; 100], 48_000);
        for _ in 0..10_000 {
            audio.play(&clip, Play::default());
        }
        audio.set_master(0.5);
        audio.mend();
        assert!(!audio.is_live());
    }

    #[test]
    fn a_device_that_comes_late_or_after_one_is_lost_is_taken_up() {
        use std::{sync::Mutex, time::Instant};
        /// What the audio thread of each output opened would take from.
        static HEARD: Mutex<Vec<Receiver<Command>>> = Mutex::new(Vec::new());
        static TRIES: AtomicBool = AtomicBool::new(false);
        /// Finds nothing the first time.
        fn opener() -> Result<Live, String> {
            if !TRIES.swap(true, Ordering::Relaxed) {
                return Err("no output device".to_string());
            }
            let (tx, rx) = sync_channel(QUEUE);
            HEARD.lock().unwrap().push(rx);
            Ok(Live {
                tx,
                rate: 48_000,
                lost: Arc::default(),
                _stream: None,
            })
        }
        let wait = |audio: &mut Audio| {
            let deadline = Instant::now() + Duration::from_secs(20);
            while !audio.is_live() && Instant::now() < deadline {
                std::thread::sleep(Duration::from_millis(10));
                audio.mend();
            }
        };
        let mut audio = Audio::open_by(opener);
        audio.set_master(0.25);
        audio.mend();
        assert!(!audio.is_live(), "there is none yet");
        wait(&mut audio);
        assert!(audio.is_live(), "one has come");

        let live = audio.live.as_ref().unwrap();
        live.lost.store(true, Ordering::Relaxed);
        audio.mend();
        assert!(!audio.is_live(), "the dead stream is let go");
        wait(&mut audio);
        assert!(audio.is_live(), "another is opened in its place");
        audio.mend();
        let heard = HEARD.lock().unwrap();
        assert_eq!(heard.len(), 2, "and only one");
        for at_the_volume in heard.iter() {
            let first = at_the_volume.try_recv();
            assert!(matches!(first, Ok(Command::Master(g)) if g == 0.25));
        }
    }

    #[test]
    fn a_hiccup_is_not_a_lost_device() {
        for kind in [ErrorKind::StreamInvalidated, ErrorKind::DeviceNotAvailable] {
            assert!(loses_device(kind), "{kind:?}");
        }
        for kind in [ErrorKind::Xrun, ErrorKind::DeviceChanged] {
            assert!(!loses_device(kind), "{kind:?}");
        }
    }

    #[test]
    fn frames_fit_any_channel_count() {
        let mut mono = [0.0f32; 1];
        write_frame(&mut mono, 0.2, 0.4);
        assert!((mono[0] - 0.3).abs() < 1e-6);
        let mut quad = [1i16; 4];
        write_frame(&mut quad, 1.0, -1.0);
        assert_eq!(quad[0], i16::MAX);
        assert!(quad[1] <= -i16::MAX);
        assert_eq!(&quad[2..], &[i16::EQUILIBRIUM; 2]);
        let mut unsigned = [0u16; 2];
        write_frame(&mut unsigned, 0.0, 0.0);
        assert_eq!(unsigned, [u16::EQUILIBRIUM; 2]);
    }
}
