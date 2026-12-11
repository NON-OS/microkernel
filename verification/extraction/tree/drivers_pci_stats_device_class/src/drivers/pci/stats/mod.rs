// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/drivers/pci/stats/` this crate reaches, each included by #[path].

#[path = "../../../../../../../../src/drivers/pci/stats/device_class.rs"]
pub mod device_class;

pub use device_class::DeviceClassStats;
