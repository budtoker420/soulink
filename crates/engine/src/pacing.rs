//! Frame pacing: how often a frame is drawn, apart from how often the world
//! ticks. The simulation keeps its own fixed rate ([`crate::FixedTimestep`])
//! whatever this says; a cap only spaces out the frames drawn between ticks.
//!
//! [`FramePacer`] is the arithmetic: given when each frame really started,
//! when the next one is due. It never reads the clock, so it is tested
//! without one. The loop in `app.rs` does the waiting, by [`wait_for`]: a
//! timed wait for most of the way (which the OS may overshoot by a
//! millisecond or more) and a short spin for the last stretch.

use std::time::{Duration, Instant};

/// The fastest frame rate a cap may ask for; anything above is unlimited in
/// all but name.
pub const MAX_FPS: u32 = 1000;

/// How the engine paces the frames it draws.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum FrameCap {
    /// In step with the display's refresh, without tearing.
    #[default]
    Vsync,
    /// At most this many frames a second, without vsync. Clamped to 1 to
    /// [`MAX_FPS`].
    Fps(u32),
    /// As fast as the machine can, without vsync.
    Unlimited,
}

impl FrameCap {
    /// Whether frames wait for the display's refresh.
    pub fn vsync(self) -> bool {
        self == FrameCap::Vsync
    }

    /// The time between frames, if there is a cap.
    pub fn interval(self) -> Option<Duration> {
        match self {
            FrameCap::Fps(n) => Some(Duration::from_secs_f64(
                1.0 / f64::from(n.clamp(1, MAX_FPS)),
            )),
            FrameCap::Vsync | FrameCap::Unlimited => None,
        }
    }
}

/// When the next frame is due under a cap.
///
/// Frames are due on a steady beat, one interval apart, so a frame that
/// starts a little late (the wait overshot) does not push every later one
/// back: the rate holds. A frame that starts more than half an interval
/// late (the frame itself ran long, or the game stalled) starts a new beat
/// from itself, so lost time is never made up with a burst of quick frames.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct FramePacer {
    interval: Option<Duration>,
    next: Option<Instant>,
}

impl FramePacer {
    pub fn new(cap: FrameCap) -> Self {
        Self {
            interval: cap.interval(),
            next: None,
        }
    }

    /// Changes the cap. A new cap starts its own beat with the next frame.
    pub fn set_cap(&mut self, cap: FrameCap) {
        let interval = cap.interval();
        if interval != self.interval {
            self.interval = interval;
            self.next = None;
        }
    }

    /// When the next frame may start, or `None` for at once.
    pub fn deadline(&self) -> Option<Instant> {
        self.next
    }

    /// Whether a frame may start at `now`.
    pub fn is_due(&self, now: Instant) -> bool {
        self.next.is_none_or(|due| now >= due)
    }

    /// A frame started at `now`: works out when the next is due.
    pub fn frame_started(&mut self, now: Instant) {
        let Some(interval) = self.interval else {
            self.next = None;
            return;
        };
        self.next = Some(match self.next {
            Some(due) if now < due + interval / 2 => due + interval,
            _ => now + interval,
        });
    }
}

/// How long before a deadline the timed wait hands over to spinning: more
/// than the OS's timers overshoot by, little enough not to burn a core.
pub const SPIN: Duration = Duration::from_micros(1500);

/// What to do at `now` about a frame due at `due`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Wait {
    /// Draw it now.
    Ready,
    /// Sleep (handling any events meanwhile) until this time, then ask again.
    Until(Instant),
    /// Close enough: spin until this time, then draw.
    Spin(Instant),
}

/// The wait for a frame due at `due` (`None`: due already), seen at `now`.
pub fn wait_for(now: Instant, due: Option<Instant>) -> Wait {
    match due {
        None => Wait::Ready,
        Some(due) if now >= due => Wait::Ready,
        Some(due) if due - now > SPIN => Wait::Until(due - SPIN),
        Some(due) => Wait::Spin(due),
    }
}

/// Busy-waits until `at`, yielding the core to anything else that wants it.
/// Only for the last [`SPIN`] or so before a deadline.
pub fn spin_until(at: Instant) {
    while Instant::now() < at {
        std::thread::yield_now();
    }
}

/// Has every other program go before this one wherever they want the same
/// core, or ends that: for work that fills the whole machine, such as the
/// game's setup. Only between the usual priority and the one below it, so
/// one the player started it at that is neither is left alone. Does nothing
/// on a system other than Windows.
pub fn give_way(on: bool) {
    #[cfg(windows)]
    {
        use std::ffi::c_void;
        #[link(name = "kernel32")]
        unsafe extern "system" {
            safe fn GetCurrentProcess() -> *mut c_void;
            fn GetPriorityClass(process: *mut c_void) -> u32;
            fn SetPriorityClass(process: *mut c_void, class: u32) -> i32;
        }
        const NORMAL: u32 = 0x20;
        const BELOW_NORMAL: u32 = 0x4000;
        let (from, to) = if on {
            (NORMAL, BELOW_NORMAL)
        } else {
            (BELOW_NORMAL, NORMAL)
        };
        let me = GetCurrentProcess();
        // SAFETY: the handle is this process's own, which is always good.
        unsafe {
            if GetPriorityClass(me) == from {
                SetPriorityClass(me, to);
            }
        }
    }
    #[cfg(not(windows))]
    let _ = on;
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ms(n: f64) -> Duration {
        Duration::from_secs_f64(n / 1000.0)
    }

    #[test]
    fn caps_and_their_intervals() {
        assert_eq!(FrameCap::default(), FrameCap::Vsync);
        assert!(FrameCap::Vsync.vsync());
        assert!(!FrameCap::Unlimited.vsync() && !FrameCap::Fps(60).vsync());
        assert_eq!(FrameCap::Vsync.interval(), None);
        assert_eq!(FrameCap::Unlimited.interval(), None);
        assert_eq!(FrameCap::Fps(50).interval(), Some(ms(20.0)));
        // Nonsense rates are clamped rather than dividing by zero.
        assert_eq!(FrameCap::Fps(0).interval(), Some(Duration::from_secs(1)));
        assert_eq!(FrameCap::Fps(u32::MAX).interval(), Some(ms(1.0)));
    }

    #[test]
    fn no_cap_means_no_deadline() {
        let t0 = Instant::now();
        for cap in [FrameCap::Vsync, FrameCap::Unlimited] {
            let mut p = FramePacer::new(cap);
            for i in 0..5 {
                p.frame_started(t0 + ms(i as f64));
                assert_eq!(p.deadline(), None);
                assert!(p.is_due(t0));
            }
        }
    }

    #[test]
    fn late_starts_do_not_drift() {
        // Each wait overshoots by 0.7 ms; the beat stays on 60 a second.
        let t0 = Instant::now();
        let step = FrameCap::Fps(60).interval().unwrap();
        let mut p = FramePacer::new(FrameCap::Fps(60));
        p.frame_started(t0);
        for i in 1..=600u32 {
            let due = p.deadline().unwrap();
            assert_eq!(due, t0 + step * i, "frame {i}");
            p.frame_started(due + ms(0.7));
        }
    }

    #[test]
    fn a_long_frame_starts_a_new_beat_without_a_burst() {
        let t0 = Instant::now();
        let step = ms(10.0);
        let mut p = FramePacer::new(FrameCap::Fps(100));
        p.frame_started(t0);
        assert_eq!(p.deadline(), Some(t0 + step));
        // The game stalls for a second.
        let late = t0 + Duration::from_secs(1);
        p.frame_started(late);
        assert_eq!(p.deadline(), Some(late + step));
        assert!(!p.is_due(late + ms(9.0)));
        // A frame 6 ms late (more than half an interval) restarts the beat
        // too; one 4 ms late keeps it.
        let due = p.deadline().unwrap();
        p.frame_started(due + ms(6.0));
        assert_eq!(p.deadline(), Some(due + ms(6.0) + step));
        let due = p.deadline().unwrap();
        p.frame_started(due + ms(4.0));
        assert_eq!(p.deadline(), Some(due + step));
    }

    #[test]
    fn after_any_start_the_next_frame_is_at_least_half_an_interval_away() {
        // However the starts fall, no two frames come closer than half an
        // interval: there is never a burst.
        let t0 = Instant::now();
        let step = ms(8.0);
        let mut p = FramePacer::new(FrameCap::Fps(125));
        let mut now = t0;
        for i in 0..400u64 {
            p.frame_started(now);
            let due = p.deadline().unwrap();
            assert!(due - now >= step / 2, "start {i}");
            // Start the next frame anywhere from on time to 3 intervals late.
            now = due + ms((i * 7919 % 2400) as f64 / 100.0);
        }
    }

    #[test]
    fn changing_the_cap_restarts_the_beat() {
        let t0 = Instant::now();
        let mut p = FramePacer::new(FrameCap::Fps(30));
        p.frame_started(t0);
        assert!(p.deadline().is_some());
        // The same interval changes nothing.
        let before = p.deadline();
        p.set_cap(FrameCap::Fps(30));
        assert_eq!(p.deadline(), before);
        p.set_cap(FrameCap::Fps(144));
        assert_eq!(p.deadline(), None, "the next frame is not held back");
        p.frame_started(t0);
        assert_eq!(
            p.deadline(),
            Some(t0 + FrameCap::Fps(144).interval().unwrap())
        );
        p.set_cap(FrameCap::Vsync);
        assert_eq!(p.deadline(), None);
        p.frame_started(t0);
        assert_eq!(p.deadline(), None);
    }

    #[test]
    fn waits_sleep_most_of_the_way_then_spin() {
        let t0 = Instant::now();
        assert_eq!(wait_for(t0, None), Wait::Ready);
        assert_eq!(wait_for(t0, Some(t0)), Wait::Ready);
        assert_eq!(wait_for(t0 + ms(1.0), Some(t0)), Wait::Ready);
        let due = t0 + ms(10.0);
        assert_eq!(wait_for(t0, Some(due)), Wait::Until(due - SPIN));
        assert_eq!(wait_for(due - SPIN, Some(due)), Wait::Spin(due));
        assert_eq!(wait_for(due - ms(0.2), Some(due)), Wait::Spin(due));
    }

    #[test]
    fn spinning_reaches_the_deadline() {
        let at = Instant::now() + ms(1.0);
        spin_until(at);
        assert!(Instant::now() >= at);
        // A deadline already past returns at once.
        spin_until(at);
    }
}
