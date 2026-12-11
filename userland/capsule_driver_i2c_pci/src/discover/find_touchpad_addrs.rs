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
use nonos_libc::{slice::broker::device_list, DeviceRecord, BAR_KIND_NONE, BUS_KIND_ACPI};

use super::acpi_touchpad::AcpiTouchpad;
use super::defs::{CLASS_I2C_HID, MAX_DEVICES};

/// The touchpad entry a kernel I2C-HID record describes. The record layout
/// is set by src/hardware/broker/acpi_i2c/hid_record.rs. Its bars[0] is
/// kind None, a name the list shows every caller, and its base the host
/// device_id: u64::MAX for none, and 0 a PCI id like any other. A bar of
/// any other kind is a window whose base reads 0 to us, so it names none.
fn touchpad_of(r: &DeviceRecord) -> Option<AcpiTouchpad> {
    if r.bus_kind != BUS_KIND_ACPI || r.class != CLASS_I2C_HID {
        return None;
    }
    let bar = r.bars[0];
    let named = bar.kind == BAR_KIND_NONE && bar.base != u64::MAX;
    Some(AcpiTouchpad {
        addr: (r.vendor & 0x7F) as u8,
        desc_reg: r.device,
        controller_idx: r.pci_progif.checked_sub(1),
        host: named.then_some(bar.base),
        host_name: (bar.size as u32).to_le_bytes(),
        speed_hz: bar.aux,
        info: bar.flags,
        gpio_pin: r.irq_source as u16,
        gpio_community: r.irq_pin,
    })
}

/// Collect every ACPI-declared i2c-HID device into `out`, returning how many
/// were written. Firmware for a chassis with several possible pads (HP ships
/// ELAN2513 and ELAN0712 variants of the same laptop) declares them all and
/// gates the real one behind a `_STA` method the kernel cannot evaluate, so
/// the caller treats each entry as a candidate and lets the bus probe decide.
pub fn find_touchpad_addrs(out: &mut [AcpiTouchpad]) -> usize {
    let mut buf = [DeviceRecord::empty(); MAX_DEVICES];
    let n = device_list(0, &mut buf[..MAX_DEVICES as usize]);
    if n <= 0 {
        return 0;
    }
    let mut count = 0;
    for r in &buf[..core::cmp::min(n as usize, MAX_DEVICES)] {
        if count >= out.len() {
            break;
        }
        if let Some(tp) = touchpad_of(r) {
            out[count] = tp;
            count += 1;
        }
    }
    count
}
