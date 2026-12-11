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

//! MTP brought up on the machine (docs/apple/input.md): its own IOMMU
//! domain, attached to the DART and stream the tree names, holds every
//! buffer its RTKit asks for; there is no identity or bypass mapping. On the
//! M5 that stream is 0, as its ADT `mapper-mtp` says, where Asahi Linux
//! M2 tree gives 1: the stage takes it from the ADT of the machine.
//!
//! Bring-up waits at most BRING_UP_NS, and POLLS_MAX polls. If RTKit
//! crashes, refuses or does not answer in time, every run is unmapped and
//! then freed (`mtp_bring_up`), and only then is the domain dropped, which
//! turns the stream off and frees its tables.

use crate::arch::aarch64::mmu::pointer::device;
use crate::memory::iommu::{capabilities, DeviceAddress, IommuDomain};

use super::super::asc_window::AscWindow;
use super::super::coproc_memory::CoprocMemory;
use super::super::coproc_memory_kernel::{DomainSpace, RunFrames};
use super::super::dockchannel::Channel;
use super::super::dockchannel_window::ChannelWindow;
use super::super::mtp_bring_up::bring_up;
use super::super::rtkit_session::Session;
use super::described;

/// The longest bring-up may take.
pub const BRING_UP_NS: u64 = 2_000_000_000;

/// MTP running: its session, the memory its RTKit was given, and the
/// DockChannel its HID transport speaks over.
pub struct Mtp {
    pub session: Session<AscWindow>,
    pub memory: CoprocMemory<DomainSpace, RunFrames>,
    pub channel: Channel<ChannelWindow>,
}

/// A window at its device alias: the boot mapped MTP windows as device
/// memory (`mmu::boot_devices`) before any driver ran.
fn mapped(window: (u64, u64)) -> (u64, u64) {
    (device::<u8>(window.0, 0) as u64, window.1)
}

pub fn start() -> Result<Mtp, &'static str> {
    let info = match described() {
        Some(Ok(Some(info))) => *info,
        Some(Ok(None)) | None => return Err("the device tree names no MTP"),
        Some(Err(_)) => return Err("the device tree's MTP was read wrongly"),
    };
    let domain = IommuDomain::allocate().map_err(|_| "no IOMMU domain for MTP")?;
    domain
        .attach_device(DeviceAddress::dart(info.dart, info.stream))
        .map_err(|_| "MTP's DART stream would not attach")?;
    let reach = 1u64.checked_shl(u32::from(capabilities().address_width_bits)).unwrap_or(0);
    let mut memory = CoprocMemory::new(DomainSpace(domain), RunFrames, (0, reach))
        .ok_or("MTP's DART reaches no whole page")?;
    let (va, len) = mapped(info.mailbox);
    // SAFETY: the boot mapped the window of the mailbox as device memory at
    // this alias (`mmu::boot_devices`), and it stays mapped.
    let regs = unsafe { AscWindow::new(va, len) }.ok_or("MTP's mailbox window too small")?;
    let (config, data) = (mapped(info.config), mapped(info.data));
    // SAFETY: the boot mapped both DockChannel windows as device memory at
    // these aliases (`mmu::boot_devices`), and they stay mapped.
    let window =
        unsafe { ChannelWindow::new(config, data) }.ok_or("DockChannel windows too small")?;
    let channel = Channel::new(window, info.fifo).ok_or("a DockChannel with no FIFO")?;
    let deadline = crate::time::monotonic_ns().saturating_add(BRING_UP_NS);
    match bring_up(regs, &mut memory, || crate::time::monotonic_ns() >= deadline) {
        Ok(session) => Ok(Mtp { session, memory, channel }),
        Err(_) => {
            // `bring_up` stopped the memory: runs unmapped, then freed. The
            // domain goes now, turning the stream of MTP off; a run whose unmap
            // failed keeps its memory out of the allocator, and if the
            // stream will not go off either, the domain keeps its tables.
            drop(memory);
            Err("MTP's RTKit did not start")
        }
    }
}
