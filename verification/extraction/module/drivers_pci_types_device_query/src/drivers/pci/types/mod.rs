// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/drivers/pci/types/` this crate reaches, each included by #[path].

#[path = "../../../../../../../../src/drivers/pci/types/address.rs"]
pub mod address;

#[path = "../../../../../../../../src/drivers/pci/types/bar.rs"]
pub mod bar;

#[path = "../../../../../../../../src/drivers/pci/types/capability.rs"]
pub mod capability;

#[path = "../../../../../../../../src/drivers/pci/types/class_code.rs"]
pub mod class_code;

#[path = "../../../../../../../../src/drivers/pci/types/device.rs"]
pub mod device;

#[path = "../../../../../../../../src/drivers/pci/types/device_id.rs"]
pub mod device_id;

#[path = "../../../../../../../../src/drivers/pci/types/device_query.rs"]
pub mod device_query;

#[path = "../../../../../../../../src/drivers/pci/types/header.rs"]
pub mod header;

#[path = "../../../../../../../../src/drivers/pci/types/msi.rs"]
pub mod msi;

#[path = "../../../../../../../../src/drivers/pci/types/pcie.rs"]
pub mod pcie;

#[path = "../../../../../../../../src/drivers/pci/types/power.rs"]
pub mod power;

pub use address::PciAddress;
pub use bar::PciBar;
pub use capability::{PciCapability, PcieCapability};
pub use class_code::ClassCode;
pub use device::PciDevice;
pub use device_id::DeviceId;
pub use header::HeaderType;
pub use msi::{MsiInfo, MsixInfo};
pub use pcie::{PcieDeviceType, PcieInfo};
pub use power::PowerManagementInfo;
