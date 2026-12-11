// NONOS Operating System (AGPL-3.0-or-later)
//! The device matcher of the kernel: the class and id classifier and the
//! family-to-driver table, each file mounted as the kernel builds it. A
//! device list has ids and classes, not BARs, so classify_device (which reads
//! BARs) is not part of the replay; classify_family is what it calls first.

#[path = "../../../../../src/hardware/inventory/classify.rs"]
mod classify;
#[path = "../../../../../src/hardware/inventory/classify_display.rs"]
mod classify_display;
#[path = "../../../../../src/hardware/inventory/classify_network.rs"]
mod classify_network;
#[path = "../../../../../src/hardware/inventory/classify_serial_bus.rs"]
mod classify_serial_bus;
#[path = "../../../../../src/hardware/inventory/classify_storage.rs"]
mod classify_storage;
#[path = "../../../../../src/hardware/inventory/driver.rs"]
mod driver;
#[path = "../../../../../src/hardware/inventory/emmc.rs"]
mod emmc;
#[path = "../../../../../src/hardware/inventory/family.rs"]
mod family;
#[path = "../../../../../src/hardware/inventory/intel_ethernet_ids.rs"]
mod intel_ethernet_ids;
#[path = "../../../../../src/hardware/inventory/mediatek_ids.rs"]
mod mediatek_ids;
#[path = "../../../../../src/hardware/inventory/realtek_ids.rs"]
mod realtek_ids;
#[path = "../../../../../src/hardware/inventory/sd_host.rs"]
mod sd_host;
#[path = "../../../../../src/hardware/inventory/vmd.rs"]
mod vmd;

pub use classify::classify_family;
pub use driver::family_driver;
pub use family::HardwareFamily;

/// The kernel `svga_ports` on a record that carries BARs, as the broker
/// builds one: whether an SVGA II function index and value ports are in
/// the BAR its vendor id puts them in. A device list has no BARs, so the
/// replay does not reach it; tests/svga_ports.rs does.
pub fn svga_ports(rec: &crate::hardware::broker::DeviceRecord) -> bool {
    classify_display::svga_ports(rec)
}
