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

//! The service names the instances of each driver register.

use super::table::Driver;

impl Driver {
    /// The service name of instance `n` of this driver, `None` past the
    /// last one known. virtio-blk serves one function per instance; the
    /// others serve one controller under their `0` name, and the next names
    /// are looked up as well, so a kernel that
    /// registers a second NVMe or SATA instance has its disks listed with
    /// no change here, and a name nobody registered costs one lookup.
    pub fn service(self, n: u8) -> Option<&'static [u8]> {
        let names: &[&'static [u8]] = match self {
            Driver::VirtioBlk => return virtio_blk(n),
            Driver::Nvme => &[b"driver.nvme0", b"driver.nvme1", b"driver.nvme2", b"driver.nvme3"],
            Driver::Ahci => &[b"driver.ahci0", b"driver.ahci1", b"driver.ahci2", b"driver.ahci3"],
            Driver::Wire => &[b"driver.sdhci0"],
            Driver::Ufs => &[b"driver.ufs0"],
            Driver::Rtsx => &[b"driver.rtsx0"],
            Driver::Ide => &[b"driver.piix_ide0"],
            Driver::Scsi => &[
                b"driver.virtio_scsi0",
                b"driver.pvscsi0",
                b"driver.buslogic0",
                b"driver.mpt0",
                b"driver.storvsc0",
            ],
        };
        names.get(n as usize).copied()
    }

    /// How many instance names [`Driver::service`] knows.
    pub fn instances(self) -> u8 {
        match self {
            Driver::Wire | Driver::Ufs | Driver::Rtsx | Driver::Ide => 1,
            Driver::VirtioBlk | Driver::Nvme | Driver::Ahci => 4,
            Driver::Scsi => 5,
        }
    }

    /// How many disks one service of this driver may hold, each asked for
    /// by its unit: an IDE controller four (two channels, two drives
    /// each), a SCSI host sixteen as the shared SCSI server keeps them.
    pub fn units(self) -> u16 {
        match self {
            Driver::Ide => 4,
            Driver::Scsi => 16,
            _ => 1,
        }
    }
}

/// The kernel starts one virtio-blk instance per PCI function, in the order
/// the broker lists them, up to four (virtio_blk_capsule/instances.rs).
/// Written as match arms, not array entries: the capability audit reads each
/// name as the evidence that a client of this crate needs StoreWrite.
fn virtio_blk(n: u8) -> Option<&'static [u8]> {
    Some(match n {
        0 => &b"driver.virtio_blk0"[..],
        1 => &b"driver.virtio_blk1"[..],
        2 => &b"driver.virtio_blk2"[..],
        3 => &b"driver.virtio_blk3"[..],
        _ => return None,
    })
}
