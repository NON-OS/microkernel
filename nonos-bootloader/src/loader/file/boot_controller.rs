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

//! The PCI function this loader was read through, asked of the firmware: the
//! nearest handle on the device path of its volume that is a PCI function.

use uefi::prelude::*;
use uefi::proto::device_path::{DevicePath, DeviceType};
use uefi::proto::unsafe_protocol;
use uefi::table::boot::{OpenProtocolAttributes, OpenProtocolParams};

use super::own_volume::own_volume;

/// EFI_PCI_IO_PROTOCOL (UEFI 2.10, 14.4) up to GetLocation, the one member
/// used here.
#[repr(C)]
#[unsafe_protocol("4cf5b200-68b8-4ca5-9eec-b23e3f50029a")]
struct PciIo {
    _before: [usize; 14],
    location: unsafe extern "efiapi" fn(
        this: *const PciIo,
        segment: *mut usize,
        bus: *mut usize,
        device: *mut usize,
        function: *mut usize,
    ) -> Status,
}

/// Segment, bus, device and function. None after a network start, where there
/// is no volume, and when a hardware node stands between that function and the
/// volume: a disk behind a controller the firmware names no function for.
pub fn boot_controller(bs: &BootServices) -> Option<(usize, usize, usize, usize)> {
    let volume = own_volume(bs)?;
    let get = |handle| OpenProtocolParams { handle, agent: bs.image_handle(), controller: None };
    let handle = {
        /* SAFETY: GetProtocol borrows the interface for the life of `path`
         * alone, and nothing here uninstalls it while it is held. */
        let path = unsafe {
            bs.open_protocol::<DevicePath>(get(volume), OpenProtocolAttributes::GetProtocol)
        };
        let path = path.ok()?;
        let mut rest: &DevicePath = &path;
        let handle = bs.locate_device_path::<PciIo>(&mut rest).ok()?;
        if rest.node_iter().any(|n| n.device_type() == DeviceType::HARDWARE) {
            return None;
        }
        handle
    };
    /* SAFETY: as above; the bus driver of the firmware keeps the protocol. */
    let pci =
        unsafe { bs.open_protocol::<PciIo>(get(handle), OpenProtocolAttributes::GetProtocol) };
    let pci = pci.ok()?;
    let (mut segment, mut bus, mut device, mut function) = (0, 0, 0, 0);
    // SAFETY: `pci` is the interface the firmware installed, passed back as
    // its own `this`, and the four places outlive the call.
    let status =
        unsafe { (pci.location)(&*pci, &mut segment, &mut bus, &mut device, &mut function) };
    status.is_success().then_some((segment, bus, device, function))
}
