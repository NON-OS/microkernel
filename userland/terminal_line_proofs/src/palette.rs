// NONOS Operating System (AGPL-3.0-or-later)
//! The `palette` module of the capsule, as far as the painter, the pointer
//! and the key gate of the palette reach into it: the entries, the filter,
//! the cap, the state and the decision a key-down makes.

pub use crate::entry::{Action, Entry, Kind};
pub use crate::filter::filter;
pub use crate::geom::MAX_ROWS;
pub use crate::state::Palette;

#[path = "../../capsule_terminal/src/palette/keys.rs"]
pub mod keys;

#[cfg(test)]
#[path = "palette_key_tests.rs"]
mod key_tests;
