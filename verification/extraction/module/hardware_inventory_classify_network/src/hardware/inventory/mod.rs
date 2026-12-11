// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/hardware/inventory/` this crate reaches, each included by #[path].

#[path = "../../../../../../../src/hardware/inventory/classify_network.rs"]
pub mod classify_network;

#[path = "../../../../../../../src/hardware/inventory/family.rs"]
pub mod family;

#[path = "../../../../../../../src/hardware/inventory/intel_ethernet_ids.rs"]
pub mod intel_ethernet_ids;

#[path = "../../../../../../../src/hardware/inventory/mediatek_ids.rs"]
pub mod mediatek_ids;

#[path = "../../../../../../../src/hardware/inventory/realtek_ids.rs"]
pub mod realtek_ids;

pub use family::HardwareFamily;
pub use intel_ethernet_ids::{E1000E_DEVICE_IDS, E1000_DEVICE_IDS, IGB_DEVICE_IDS, IGC_DEVICE_IDS, IXGBE_DEVICE_IDS};
pub use realtek_ids::RTL8852BE_DEVICE_IDS;
pub use realtek_ids::{RTL8139_DEVICE_ID, RTL8169_DEVICE_IDS, RTL8821CE_DEVICE_IDS, RTL8822CE_DEVICE_IDS};
