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

//! The disk an install writes, as the person chose it from the scan: the
//! device, its print and what its driver said of it then. Every check of
//! an install against the chosen disk is asked here (`nonos_disk::Install`).

use nonos_disk::{BlockSink, InstallTarget, NonosImage, SinkError, ToolsRefusal, WriteError};

use super::booted::Booted;
use super::chosen::{ask, running_from};
use super::same_disk::{identity_now, same_part, Answer, Seen};
use super::survey::Disk;
use super::tools_gate::tools_gate_for;
use crate::device::{BlockDevice, Identity};
use crate::sink::DeviceSink;

pub struct TargetDisk {
    pub sink: DeviceSink,
    row: Seen<Identity>,
    print: [u8; 32],
}

impl TargetDisk {
    /// `None` for a row that is no target.
    pub fn new(disk: &Disk) -> Option<TargetDisk> {
        let (device, print) = (disk.device?, disk.print?);
        let row = Seen { sectors: device.sectors, block: disk.block, identity: disk.identity };
        Some(TargetDisk { sink: DeviceSink { device }, row, print })
    }

    pub fn device(&self) -> BlockDevice {
        self.sink.device
    }
}

impl InstallTarget for TargetDisk {
    fn sink(&mut self) -> &mut dyn BlockSink {
        &mut self.sink
    }

    fn tools_gate(&mut self, image: &NonosImage<'_>) -> Result<(), ToolsRefusal> {
        tools_gate_for(&self.sink.device, image)
    }

    // The two refusals of the scan, then the driver asked again for the
    // part behind the same port and unit.
    fn check_disk(&mut self) -> Result<(), WriteError> {
        let d = self.sink.device;
        if Booted::ask().by(&d).is_some() || running_from(ask(), d.driver, d.instance) {
            return Err(WriteError::TargetKept);
        }
        match same_part(&self.row, answer(&self.row, d)) {
            Ok(true) => Ok(()),
            Ok(false) => Err(WriteError::TargetChanged),
            Err(status) => Err(WriteError::Sink(SinkError(status))),
        }
    }

    fn print(&self) -> [u8; 32] {
        self.print
    }
}

fn answer(row: &Seen<Identity>, d: BlockDevice) -> Answer<Identity> {
    let named = |n: BlockDevice| identity_now(row, n.identity()).map(|identity| (n, identity));
    let part = BlockDevice::at(d.driver, d.instance, d.port, d.unit)
        .and_then(|now| now.map(named).transpose());
    match part {
        Ok(None) => Answer::Gone,
        Err(e) => Answer::Silent(e.code()),
        Ok(Some((n, identity))) => {
            Answer::Part(Seen { sectors: n.sectors, block: n.geometry.lba_size(), identity })
        }
    }
}
