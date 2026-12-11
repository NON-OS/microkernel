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

//! `init`: scans every PCI function once (later or racing calls wait for
//! that scan) and logs the valid devices found to serial.

use super::device::{device_exists, read_device};
use super::types::{devices, put, MAX_DEVICES, SCAN};
use crate::sys::serial;

/// Lists every PCI function, once; a later call, or one racing the first,
/// waits for that scan and returns.
pub fn init() {
    let mut fresh = false;
    SCAN.call_once(|| {
        fresh = true;
        scan()
    });
    if !fresh {
        return;
    }
    let mut l = serial::Line::new();
    l.str(b"[PCI] Found ").dec(devices().len() as u64).str(b" devices").end();
    for dev in devices() {
        if dev.is_valid() {
            log_device(dev);
        }
    }
}

fn scan() -> usize {
    serial::println(b"[PCI] Enumerating PCI devices...");
    let mut count: u32 = 0;
    for bus in 0..=255u8 {
        for device in 0..32u8 {
            if device_exists(bus, device, 0) {
                let dev = read_device(bus, device, 0);
                if count < MAX_DEVICES as u32 {
                    put(count as usize, dev);
                    count += 1;
                } else {
                    super::listed::left_out_on(bus);
                }
                if dev.header_type & 0x80 != 0 {
                    for function in 1..8u8 {
                        if device_exists(bus, device, function) {
                            let dev = read_device(bus, device, function);
                            if count < MAX_DEVICES as u32 {
                                put(count as usize, dev);
                                count += 1;
                            } else {
                                super::listed::left_out_on(bus);
                            }
                        }
                    }
                }
            }
        }
    }
    count as usize
}

fn log_device(dev: &super::types::PciDevice) {
    let name = match (dev.class, dev.subclass, dev.prog_if) {
        (0x0C, 0x03, 0x30) => "xHCI USB 3.0",
        (0x0C, 0x03, 0x20) => "EHCI USB 2.0",
        (0x0C, 0x03, 0x10) => "OHCI USB 1.1",
        (0x0C, 0x03, 0x00) => "UHCI USB 1.0",
        (0x01, 0x06, _) => "SATA AHCI",
        (0x01, 0x08, _) => "NVMe",
        (0x02, 0x00, _) => "Ethernet",
        (0x03, 0x00, _) => "VGA Controller",
        (0x06, 0x00, _) => "Host Bridge",
        (0x06, 0x01, _) => "ISA Bridge",
        (0x06, 0x04, _) => "PCI-PCI Bridge",
        _ => "",
    };
    if !name.is_empty() {
        let mut l = serial::Line::new();
        l.str(b"[PCI] ").dec(dev.bus as u64).str(b":").dec(dev.device as u64).str(b".");
        l.dec(dev.function as u64).str(b" ").str(name.as_bytes()).str(b" (");
        l.hex(dev.vendor_id as u64).str(b":").hex(dev.device_id as u64).str(b")").end();
    }
}
