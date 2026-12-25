// NONOS Operating System (AGPL-3.0-or-later)
//! A paste into the Terminal: what its text keeps, what a paste at the
//! prompt does with one line or many, and how the capsule wires the
//! question, the run and Ctrl+C around it.

#[path = "../../capsule_terminal/src/event/paste_clean.rs"]
pub mod paste_clean;

#[cfg(test)]
#[path = "paste/tests.rs"]
mod tests;
#[cfg(test)]
#[path = "paste/wired_tests.rs"]
mod wired_tests;
