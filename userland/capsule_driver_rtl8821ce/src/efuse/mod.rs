// NONOS Operating System (AGPL-3.0-or-later)

//! The efuse: its physical cells dumped, deshuffled into the logical map,
//! the board facts read from it, and a named account of a stalled read.

mod deshuffle;
mod diag;
mod dump;
mod info;
mod layout;

pub(crate) use deshuffle::deshuffle;
pub use diag::{diag, EfuseDiag};
pub(crate) use dump::dump_physical;
pub use info::{read, EfuseInfo};
