// NONOS Operating System (AGPL-3.0-or-later)
//! The device record of the broker, which the display classifier reads.

pub mod device;

pub use device::{Bar, BarKind, DeviceRecord, BAR_FLAG_FIXED};
