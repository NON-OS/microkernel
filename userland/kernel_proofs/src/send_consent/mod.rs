// NONOS Operating System (AGPL-3.0-or-later)
//! The per-send consent rule, from the source of the kernel.
#[path = "../../../../src/security/send_consent/rule.rs"]
pub mod rule;
#[path = "../../../../src/security/send_consent/throttle.rs"]
pub mod throttle;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod throttle_tests;
