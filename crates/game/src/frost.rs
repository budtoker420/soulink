//! The frost flask (spec 4.5): thrown at the enemy looked at, it bursts and
//! chills every enemy it can reach.

/// How far from where it bursts the cold reaches, in tiles.
pub const REACH: f32 = 2.5;
/// Seconds what is caught in it is chilled for.
pub const CHILL_TIME: f32 = 5.0;
/// How far it can be thrown, in tiles.
pub const THROW: f32 = 7.0;
