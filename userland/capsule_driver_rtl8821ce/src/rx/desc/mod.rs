// NONOS Operating System (AGPL-3.0-or-later)

//! The receive descriptor: its fields, the packet info it carries, the
//! parse, and putting the descriptor back for the chip.

mod fields;
mod info;
mod parse;
mod rearm;

pub use info::*;
pub use parse::*;
pub use rearm::*;
