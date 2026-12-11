// NONOS Operating System (AGPL-3.0-or-later)
//! The broker device record, BARs and flags, mounted as the kernel builds them.

#[path = "../../../../../../src/hardware/broker/device/bar.rs"]
mod bar;
// Only BAR_FLAG_FIXED is read here.
#[allow(dead_code)]
#[path = "../../../../../../src/hardware/broker/device/flags.rs"]
mod flags;
#[path = "../../../../../../src/hardware/broker/device/record.rs"]
mod record;

pub use bar::{Bar, BarKind};
pub use flags::BAR_FLAG_FIXED;
pub use record::DeviceRecord;
