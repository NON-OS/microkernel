// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/hardware/usb_msc_capsule/` this crate reaches, each included by #[path].

#[path = "../../../../../../../src/hardware/usb_msc_capsule/error.rs"]
pub mod error;

pub use error::DriverUsbMscError;
