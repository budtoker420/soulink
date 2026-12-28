//! Tries a Discord application id against the Discord running on this
//! machine: shows two lines and a clock on your own profile for a while,
//! then takes them off again. With an id Discord does not know it says so
//! and shows nothing.
//!
//! `cargo run -p engine --example discord -- <application id> [first line] [second line] [seconds] [picture address]`

use std::{
    process::ExitCode,
    time::{Duration, SystemTime, UNIX_EPOCH},
};

use engine::discord::{Activity, Presence};

fn main() -> ExitCode {
    let mut args = std::env::args().skip(1);
    let Some(app_id) = args.next().and_then(|id| id.parse::<u64>().ok()) else {
        eprintln!(
            "usage: discord <application id> [first line] [second line] [seconds] [picture address]"
        );
        return ExitCode::from(2);
    };
    let details = args.next().unwrap_or_else(|| "Trying it out".to_string());
    let state = args
        .next()
        .unwrap_or_else(|| "From the example".to_string());
    let seconds = args
        .next()
        .and_then(|s| s.parse::<u64>().ok())
        .unwrap_or(30);
    let picture = args.next().unwrap_or_default();
    let since = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .ok()
        .map(|d| d.as_secs());
    let mut presence = Presence::open(app_id);
    presence.show(&Activity {
        details,
        state,
        since,
        picture,
    });
    println!("showing for {seconds} s, if Discord is running and knows the id");
    std::thread::sleep(Duration::from_secs(seconds));
    presence.clear();
    // A moment for the thread to hang up before the process goes.
    std::thread::sleep(Duration::from_millis(200));
    ExitCode::SUCCESS
}
