// NONOS Operating System (AGPL-3.0-or-later)
//! The broker device record, BARs and flags, mounted as the kernel builds them.

#[path = "../../../../../../src/hardware/broker/device/bar.rs"]
mod bar;
#[path = "../../../../../../src/hardware/broker/device/flags.rs"]
pub mod flags;
#[path = "../../../../../../src/hardware/broker/device/record.rs"]
mod record;

pub use bar::{Bar, BarKind};
pub use flags::BAR_FLAG_FIXED;
pub use record::DeviceRecord;

/// The BAR flags in the kernel numbering: prefetchable, 64-bit, fixed.
pub const BAR_FLAGS: [u8; 3] =
    [flags::BAR_FLAG_PREFETCH, flags::BAR_FLAG_MEM64, flags::BAR_FLAG_FIXED];
