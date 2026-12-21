// NONOS Operating System (AGPL-3.0-or-later)

//! The chip's registers: the mapped window and the access the rest of
//! the driver is written against.

mod mmio;
mod window;

pub use mmio::Mmio;
pub use window::Regs;
