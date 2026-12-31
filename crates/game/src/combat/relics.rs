//! What the worn relics change in the fight (spec 4.5,
//! [`crate::relics::Relic`]) that no row of data can say. The fight calls in
//! here from where each does its work, and each is told of with
//! [`Fighter::tell`]. As with the passives, nothing one does sets off a rule.

/// The five weapons.
mod armed;

/// What is worn beside them.
mod worn;
