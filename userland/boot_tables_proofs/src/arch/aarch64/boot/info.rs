// NONOS Operating System (AGPL-3.0-or-later)
//! The fields of `BootInfo` the table builder reads, and the kernel
//! memory region types.

#[path = "../../../../../../src/arch/aarch64/boot/info/memory.rs"]
mod memory;

#[path = "../../../../../../src/arch/fdt/find/power/info.rs"]
mod power;

pub use memory::{MemoryRegion, MemoryType};
pub use power::Power;

/// A window by base and size: the console and the shape of the MSI controller.
#[derive(Debug, Clone, Copy, Default)]
pub struct Window {
    pub base: u64,
    pub size: u64,
}

/// An Apple AIC register block and event window, the parts of the
/// kernel `AicInfo` the table builder maps.
#[derive(Debug, Clone, Copy, Default)]
pub struct Aic {
    pub core: (u64, u64),
    pub event: Option<(u64, u64)>,
}

/// The windows of MTP, the parts of the kernel `MtpInfo` the table
/// builder maps.
#[derive(Debug, Clone, Copy, Default)]
pub struct Mtp {
    pub asc: Option<(u64, u64)>,
    pub mailbox: (u64, u64),
    pub config: (u64, u64),
    pub data: (u64, u64),
}

/// A node the tree finder of the kernel found, did not find, or refused.
pub type Found<T> = Result<Option<T>, ()>;

#[derive(Debug, Clone)]
pub struct BootInfo {
    pub ram_base: u64,
    pub ram_size: u64,
    pub regions: Vec<MemoryRegion>,
    pub uart: Window,
    pub gic_dist_base: u64,
    pub gic_cpu_base: u64,
    pub gic_redist_base: u64,
    pub aic: Option<Aic>,
    pub msi: Option<(Window, ())>,
    pub pci_io_cpu_base: u64,
    pub pci_io_size: u64,
    pub pci_mmio_base: u64,
    pub pci_mmio_size: u64,
    pub rtc_base: u64,
    pub mtp: Found<Mtp>,
    pub wdt: Found<(u64, u64)>,
    pub smc: Found<(u64, u64)>,
    pub power: Result<Power, ()>,
}

impl Default for BootInfo {
    fn default() -> Self {
        BootInfo {
            ram_base: 0,
            ram_size: 0,
            regions: Vec::new(),
            uart: Window::default(),
            gic_dist_base: 0,
            gic_cpu_base: 0,
            gic_redist_base: 0,
            aic: None,
            msi: None,
            pci_io_cpu_base: 0,
            pci_io_size: 0,
            pci_mmio_base: 0,
            pci_mmio_size: 0,
            rtc_base: 0,
            mtp: Ok(None),
            wdt: Ok(None),
            smc: Ok(None),
            power: Ok(Power::NONE),
        }
    }
}

impl BootInfo {
    pub fn memory_map(&self) -> &[MemoryRegion] {
        &self.regions
    }
}
