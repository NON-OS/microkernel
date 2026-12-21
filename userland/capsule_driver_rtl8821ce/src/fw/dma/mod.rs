// NONOS Operating System (AGPL-3.0-or-later)

//! The DMA memory the firmware download stages through: its grant, its
//! bytes, and the check that the card can reach it.

mod grant;
mod mem;
mod reach;

pub use grant::Grant;
pub use mem::DmaMem;
pub use reach::*;
