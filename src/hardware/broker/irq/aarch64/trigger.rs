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

//! The trigger of a line from the device tree, for the device whose own node or
//! interrupt-map entry names it, and `configure`, which sets it.

use crate::arch::aarch64::interrupt_controller::lines;
use crate::arch::aarch64::pci_intx;
use crate::hardware::broker::described;
use crate::hardware::broker::device::DeviceRecord;
use crate::hardware::broker::irq::types::IrqBindError;

/// Whether `line` is edge triggered, never asked of the capsule: for a
/// described device from its own `interrupts`, for a PCI function from the
/// interrupt-map, and then only the line its record names. `None` for a line
/// that is not the one of this device, which its capsule may not hold.
pub(super) fn of_device(dev: &DeviceRecord, line: u32) -> Option<bool> {
    if let Some(listed) = described::trigger(dev.device_id, line) {
        return listed;
    }
    if dev.irq_source != line {
        return None;
    }
    pci_intx::trigger(line)
}

/// Set the trigger, which leaves the line masked until the bind opens it.
pub(super) fn configure(line: u32, edge: bool) -> Result<(), IrqBindError> {
    lines::set_trigger(line, edge).map_err(|_| IrqBindError::PlatformError)
}
