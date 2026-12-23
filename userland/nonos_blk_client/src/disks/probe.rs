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

//! A disk's first sectors read through its driver, what the list says
//! about them, and the row for a disk whose read failed: listed with the
//! driver's words and not offered. A disk that holds NONOS is read for
//! what an update would keep of it.

use alloc::format;

use nonos_disk::{read_installed, Keep};

use super::contents::Contents;
use super::survey::Disk;
use crate::device::BlockDevice;
use crate::sink::DeviceSink;
use crate::status_text::describe;

impl Contents {
    pub fn probe(device: &BlockDevice) -> Contents {
        Contents::read_with(device.sectors, |head| device.read(0, head).map_err(|e| e.code()))
    }

    /// For a disk that holds NONOS, what an update would keep of it, read
    /// off its table, plan and key header.
    pub fn keep(self, device: &BlockDevice) -> Option<Keep> {
        (self == Contents::Nonos).then(|| read_installed(&mut DeviceSink { device: *device }))
    }

    pub fn text(self) -> &'static str {
        match self {
            Contents::Blank => "first sectors empty",
            Contents::Nonos => "NONOS installed",
            Contents::OtherGpt => "another system (GPT)",
            Contents::Mbr => "another system (MBR)",
            Contents::Unknown => "holds data, but no partition table NONOS knows",
            Contents::Unread(_) => "did not answer a read",
        }
    }
}

/// "its first sectors did not read: the device did not answer in time".
pub(super) fn unread(device: BlockDevice, status: i32) -> Disk {
    Disk {
        driver: device.driver,
        instance: device.instance,
        unit: device.unit,
        device: None,
        size: device.bytes(),
        block: device.geometry.lba_size(),
        contents: Contents::Unread(status),
        identity: device.identity().ok().flatten(),
        print: None,
        fault: Some(format!("its first sectors did not read: {}; not offered", describe(status))),
        keep: None,
    }
}
