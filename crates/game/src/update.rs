//! Keeping the game up to date: whether a newer release is out, and putting
//! it in this one's place when the player asks.

/// What the game knows of a newer release, and the work of getting it. The
/// default is idle for good: what tests and the headless modes get.
#[derive(Debug, Default)]
pub struct Updater {}

impl Updater {
    /// What to tell the player on the screens before a run, if anything.
    pub fn line(&self) -> Option<String> {
        None
    }

    /// The player pressed the update key.
    pub fn press(&mut self) {}
}
