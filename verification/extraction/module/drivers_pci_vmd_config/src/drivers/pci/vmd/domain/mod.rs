// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/drivers/pci/vmd/domain/` this crate reaches, each included by #[path].

#[path = "../../../../../../../../../src/drivers/pci/vmd/domain/bus.rs"]
pub mod bus;

#[path = "../../../../../../../../../src/drivers/pci/vmd/domain/ids.rs"]
pub mod ids;

#[path = "../../../../../../../../../src/drivers/pci/vmd/domain/window.rs"]
pub mod window;

pub use bus::{bus_count, bus_start, cfg_offset, VMCAP, VMCONFIG};
pub use ids::{is_intel_vmd, INTEL, VMD_DEVICE_IDS};
pub use window::{pick_window, Window, MEMBAR2_RESERVED};
