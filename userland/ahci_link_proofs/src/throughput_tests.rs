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

//! The AHCI run takes the NVMe plan with 512-byte sectors and the driver's
//! own command ceiling. Each command of it must fit the port data buffer,
//! or `take` refuses it and the run stops at its first command.

use crate::constants::ata::{DATA_BUF_BYTES, MAX_SECTORS, SECTOR_SIZE};
use crate::throughput_plan::{Plan, RUN_BYTES};

const LBA: u32 = SECTOR_SIZE as u32;

#[test]
fn every_command_of_a_run_fits_the_port_buffer() {
    let p = Plan::new(1_953_525_168, LBA, MAX_SECTORS).expect("a 1 TB disk");
    assert_eq!(p.command_bytes(LBA), DATA_BUF_BYTES);
    assert_eq!(p.commands, RUN_BYTES / DATA_BUF_BYTES);
    assert_eq!(p.lba(p.commands - 1) + p.sectors as u64, RUN_BYTES / SECTOR_SIZE as u64);
}

#[test]
fn a_disk_smaller_than_the_run_is_read_inside_its_capacity() {
    for capacity in [MAX_SECTORS as u64, 1000, 2_000_003] {
        let p = Plan::new(capacity, LBA, MAX_SECTORS).expect("a plan");
        assert!(p.lba(p.commands - 1) + p.sectors as u64 <= capacity, "{capacity}");
    }
    assert_eq!(Plan::new(MAX_SECTORS as u64 - 1, LBA, MAX_SECTORS), None);
}
