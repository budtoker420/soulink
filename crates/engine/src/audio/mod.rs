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
//! Audio fails soft: with no output device, or one that will not open, an
//! [`Audio`] is silent and every call on it does nothing. Headless runs and
//! tests simply never open one.

mod mixer;
mod reverb;

use std::sync::mpsc::{Receiver, SyncSender, TrySendError, sync_channel};

use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};

pub use mixer::{BEDS, BLOCK, Clip, MASTER, MAX_VOICES, Meter, Mixer, Play, soft_clip};

/// Play commands that can wait for the audio thread at once.
const QUEUE: usize = 256;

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
    /// Kept alive for as long as sound should play.
    _stream: cpal::Stream,
}

/// A handle to the sound output, or a silent stand-in for one.
#[derive(Default)]
pub struct Audio {
    live: Option<Live>,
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

    /// Opens the default output device. Gives a silent output, and says why
    /// on stderr, if there is none or it will not open.
    pub fn open() -> Self {
        match open_default() {
            Ok(live) => Self { live: Some(live) },
            Err(why) => {
                eprintln!("sound is off: {why}");
                Self::silent()
            }
        }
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
    pub fn set_master(&self, gain: f32) {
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
    use cpal::SampleFormat as F;
    let stream = match supported.sample_format() {
        F::F32 => build::<f32>(&device, &config, mixer, rx),
        F::F64 => build::<f64>(&device, &config, mixer, rx),
        F::I16 => build::<i16>(&device, &config, mixer, rx),
        F::I32 => build::<i32>(&device, &config, mixer, rx),
        F::U16 => build::<u16>(&device, &config, mixer, rx),
        F::I8 => build::<i8>(&device, &config, mixer, rx),
        F::U8 => build::<u8>(&device, &config, mixer, rx),
        other => return Err(format!("unsupported sample format {other}")),
    }
    .map_err(|e| format!("could not open the output stream: {e}"))?;
    stream
        .play()
        .map_err(|e| format!("could not start the output stream: {e}"))?;
    Ok(Live {
        tx,
        rate,
        _stream: stream,
    })
}

/// Builds the output stream for samples of type `T`. The callback is the
/// audio thread's whole job: take new commands, mix, convert.
fn build<T>(
    device: &cpal::Device,
    config: &cpal::StreamConfig,
    mut mixer: Mixer,
    rx: Receiver<Command>,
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
        |_err| {},
        None,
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
        let audio = Audio::silent();
        assert!(!audio.is_live());
        assert_eq!(audio.device_rate(), None);
        let clip = Clip::new(vec![0.5; 100], 48_000);
        for _ in 0..10_000 {
            audio.play(&clip, Play::default());
        }
        audio.set_master(0.5);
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
