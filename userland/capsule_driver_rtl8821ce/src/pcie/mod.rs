// NONOS Operating System (AGPL-3.0-or-later)

//! The card's PCIe link: ASPM L1 and CLKREQ as far as the host allows,
//! the host's link control read, the card's own DBI window, and keeping
//! the link awake.

mod aspm;
mod awake;
mod dbi;
mod host;

pub use aspm::*;
pub use awake::*;
pub use host::*;
