// NONOS Operating System (AGPL-3.0-or-later)

//! Leisure power save: when a quiet link may sleep, entering and leaving
//! it, and the firmware pages and frames it needs.

mod download;
mod enter;
pub mod frames;
#[cfg(test)]
mod hooks;
mod join;
pub mod pages;
mod regs;
mod state;
pub mod switch;
mod watch;

pub use join::*;
pub use state::*;
pub use watch::*;
