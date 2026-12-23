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

//! What a look at the machine's disks found. A driver that did not answer
//! is a row of its own rather than dropped, so the list never looks
//! complete when it is not.

use alloc::string::String;
use alloc::vec::Vec;

use nonos_disk::Keep;

use super::contents::Contents;
use crate::device::{BlockDevice, Identity};
use crate::driver::Driver;

pub struct Disk {
    pub driver: Driver,
    /// Which of the driver's service names serves it.
    pub instance: u8,
    /// Which disk behind that service, 0 first.
    pub unit: u16,
    /// The device to install to. `None` for every row that is not a
    /// target: a driver that did not answer, a controller nothing serves,
    /// a disk that may be the one this boot came from.
    pub device: Option<BlockDevice>,
    /// Bytes, from the driver's capacity in the disk's own blocks; 0 when
    /// no driver said.
    pub size: u64,
    /// The disk's own block size in bytes; 0 when no driver said.
    pub block: u32,
    pub contents: Contents,
    pub identity: Option<Identity>,
    /// For a target, what it holds where an install writes first
    /// (`nonos_disk::fingerprint`), the same before and after the reads of
    /// the scan; `None` for every other row.
    pub print: Option<[u8; 32]>,
    /// Why this row is not a target, when it is not.
    pub fault: Option<String>,
    /// For a target that holds NONOS, what an update would keep of it, read
    /// off its table, plan and key header (`nonos_disk::read_installed`).
    pub keep: Option<Keep>,
}

/// One look at the machine's disks.
pub struct Survey {
    pub disks: Vec<Disk>,
    /// An Intel RST or VMD controller is on the bus. With it on, the NVMe
    /// and SATA disks sit behind a RAID controller no NONOS driver speaks
    /// to, and the firmware's storage mode is what brings them back.
    pub raid: bool,
}
