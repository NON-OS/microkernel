// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
//
// This program is free software: you can redistribute it and/or modify
// it under the terms of the GNU Affero General Public License as published by
// the Free Software Foundation, either version 3 of the License, or
// (at your option) any later version.
//
// This program is distributed in the hope that it will be useful,
// but WITHOUT ANY WARRANTY; without even the implied warranty of
// MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the
// GNU Affero General Public License for more details.
//
// You should have received a copy of the GNU Affero General Public License
// along with this program. If not, see <https://www.gnu.org/licenses/>.

//! The `BootInfo` record: RAM, the kernel image, the device tree, console,
//! interrupt controller, CPUs, timer, PCI windows, IOMMUs, Apple devices and
//! the memory map, all in fixed storage filled before the heap exists.

use super::limits::{MAX_CPUS, MAX_MEMORY_REGIONS};
use super::memory::MemoryRegion;
use crate::arch::aarch64::gic::GicVersion;
use crate::arch::fdt::find::aic::AicInfo;
use crate::arch::fdt::find::dart::Darts;
use crate::arch::fdt::find::msi::MsiController;
use crate::arch::fdt::find::mtp::MtpInfo;
use crate::arch::fdt::find::mtp_left_out::LeftOut;
use crate::arch::fdt::find::mtp_part::Part;
use crate::arch::fdt::find::power::Power;
use crate::arch::fdt::find::smmu::{IommuMap, SmmuInfo};
use crate::arch::fdt::find::uart::UartInfo;
use crate::arch::fdt::reserved_set::Reserved;
use crate::arch::fdt::FdtError;

#[derive(Debug, Clone)]
pub struct BootInfo {
    pub ram_base: u64,
    pub ram_size: u64,
    pub kernel_base: u64,
    pub kernel_size: u64,
    pub dtb_base: u64,
    pub dtb_size: u64,
    pub uart: UartInfo,
    /// Whether the tree named `uart`. Under a loader only a named UART is
    /// driven, and the virt PL011 the tree names equals the default guess.
    pub uart_named: bool,
    /// The GIC the tree names; `None` without a tree, and the CPU decides.
    pub gic_version: Option<GicVersion>,
    pub gic_dist_base: u64,
    /// The redistributor region of GICv3.
    pub gic_redist_base: u64,
    /// The CPU interface of GICv2.
    pub gic_cpu_base: u64,
    /// The Apple AIC the tree names in place of a GIC, which leaves every
    /// `gic_*` field above absent.
    pub aic: Option<AicInfo>,
    pub cpu_count: u32,
    /// The MPIDR affinity of each CPU in tree order: how PSCI and the GIC name it.
    pub cpu_affinities: [u64; MAX_CPUS],
    pub cpu_affinity_count: usize,
    /// Per CPU, same index: the spin-table address it waits on; `None`, PSCI.
    pub cpu_release: [Option<u64>; MAX_CPUS],
    pub timer_phys_intid: u32,
    pub timer_virt_intid: u32,
    /// The PCI host bridge config and I/O windows; zero with no PCI at all.
    pub pci_ecam_base: u64,
    pub pci_ecam_size: u64,
    pub pci_io_cpu_base: u64,
    pub pci_io_port_base: u64,
    pub pci_io_size: u64,
    /// The buses the ECAM window covers; its first megabyte is the first bus.
    pub pci_bus_start: u8,
    pub pci_bus_end: u8,
    /// The memory window the host bridge forwards to its devices. No firmware
    /// assigned a BAR before a tree boot, so the kernel assigns them from it.
    pub pci_mmio_base: u64,
    pub pci_mmio_size: u64,
    /// MMIO base of the PL031 real-time clock, zero when the board has none.
    pub rtc_base: u64,
    /// The SMMUv3 and the host bridge `iommu-map`, when the tree has one.
    pub smmu: Option<(SmmuInfo, Option<IommuMap>)>,
    /// The Apple DARTs the tree describes, or why none is described: one
    /// node described wrongly refuses them all, and every device behind one
    /// stays without DMA.
    pub darts: Result<Darts, FdtError>,
    /// The keyboard and the coprocessor of the trackpad, MTP, on an Apple machine:
    /// None without one, or why its nodes were refused.
    pub mtp: Result<Option<MtpInfo>, FdtError>,
    /// The part of its description that was refused.
    pub mtp_refused_at: Option<Part>,
    /// Why the first stage did not hand it over, though there is one.
    pub mtp_left_out: Option<LeftOut>,
    /// The device addresses its DART is meant for, base and length.
    pub mtp_range: Option<(u64, u64)>,
    /// Its SRAM, where it may name buffers of its own.
    pub mtp_sram: Option<(u64, u64)>,
    /// The watchdog window of an Apple machine, which a reboot goes through.
    pub wdt: Result<Option<(u64, u64)>, FdtError>,
    /// The SMC of an Apple machine: its ASC window, the mailbox at +0x8000.
    pub smc: Result<Option<(u64, u64)>, FdtError>,
    /// The power domains an Apple machine has behind the devices drivers will
    /// need, or why they were refused.
    pub power: Result<Power, FdtError>,
    /// The region its shared buffer lies in, where the tree says.
    pub smc_region: Result<Option<(u64, u64)>, FdtError>,
    /// The MSI controller the functions of the host bridge write to, and its map.
    pub msi: Option<(MsiController, IommuMap)>,
    /// Fixed storage: filled in `kernel_entry`, before the heap, so no `Vec`.
    pub memory_regions: [MemoryRegion; MAX_MEMORY_REGIONS],
    pub memory_region_count: usize,
    /// Inside RAM but those of not the allocator: see `Reserved`.
    pub reserved: Reserved,
    /// The initrd the loader placed, `[start, end)`, if it placed one.
    pub initrd: Option<(u64, u64)>,
}
