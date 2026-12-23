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

//! The rows a survey is made of: a disk to install to, a disk withheld, and
//! a driver that gave no disk. A target that holds NONOS is read further,
//! for what an update would keep of it.

use alloc::string::String;

use nonos_disk::fingerprint;

use super::chosen::{CHANGED, UNREAD};
use super::contents::Contents;
use super::fault::fault;
use super::same_disk::{scanned_print, NoPrint};
use super::survey::Disk;
use crate::device::BlockDevice;
use crate::driver::Driver;
use crate::error::BlkError;
use crate::sink::DeviceSink;

/// A disk to install to. `before` is its print taken before the scan
/// read it; one that reads differently after is withheld.
pub fn target(device: BlockDevice, contents: Contents, before: Option<[u8; 32]>) -> Disk {
    let identity = device.identity().ok().flatten();
    let keep = contents.keep(&device);
    let print = match scanned_print(before, print_of(&device)) {
        Ok(print) => Some(print),
        Err(NoPrint::Changed) => return withheld(device, CHANGED),
        Err(NoPrint::Unread) => return withheld(device, UNREAD),
    };
    Disk {
        driver: device.driver,
        instance: device.instance,
        unit: device.unit,
        device: Some(device),
        size: device.bytes(),
        block: device.geometry.lba_size(),
        contents,
        identity,
        print,
        fault: None,
        keep,
    }
}

/// What `device` holds where an install writes first, `None` when it does
/// not read.
pub fn print_of(device: &BlockDevice) -> Option<[u8; 32]> {
    fingerprint(&mut DeviceSink { device: *device }, device.sectors).ok()
}

/// A disk that may not be installed to, and `why`.
pub fn withheld(device: BlockDevice, why: &str) -> Disk {
    Disk {
        driver: device.driver,
        instance: device.instance,
        unit: device.unit,
        device: None,
        size: device.bytes(),
        block: device.geometry.lba_size(),
        contents: Contents::probe(&device),
        identity: device.identity().ok().flatten(),
        print: None,
        fault: Some(String::from(why)),
        keep: None,
    }
}

pub fn failed(driver: Driver, instance: u8, unit: u16, e: &BlkError) -> Disk {
    Disk {
        driver,
        instance,
        unit,
        device: None,
        size: 0,
        block: 0,
        contents: Contents::Unknown,
        identity: None,
        print: None,
        fault: Some(fault(driver, instance, e)),
        keep: None,
    }
}
