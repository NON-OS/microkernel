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

//! A tools copy over the region of an older release, into an 8 MiB
//! partition of a disk in memory. Mounted beside `mem_disk`,
//! `tools_served` and `tools_stick`.

use crate::mem_disk::MemDisk;
use crate::tools_served::served;
use crate::tools_stick::{bundle, stick, Stick};
use nonos_disk::{BlockSink, ToolsCopy, ToolsError, ToolsPlan, ToolsProgress, SECTOR_SIZE};
use nonos_toolchain_bundle::RegionError;

/* The partition: 8 MiB from sector 2048. */
pub const FIRST: u64 = 2048;
pub const SECTORS: u64 = 16_384;

pub fn older() -> Stick {
    let files = vec![bundle("rust", 900_000, 9), bundle("go", 20, 8)];
    Stick { files, refuse: None, lie: None, list_fails: None }
}

/// The release written: the test stick with its first body cut to just
/// past one stream, so each phase of a body still runs more than once.
pub fn newer() -> Stick {
    let mut s = stick();
    s.files[0] = bundle("rust", 1_100_000, 1);
    s
}

/// A disk whose partition holds the region of the older release, served.
pub fn earlier() -> MemDisk {
    let mut disk = MemDisk::new(FIRST + SECTORS);
    run(&mut older(), &mut disk).expect("the older copy");
    assert_eq!(served(&disk, FIRST, SECTORS, &older().records()).unwrap(), ["go", "rust"]);
    disk
}

pub fn again(disk: &MemDisk) -> MemDisk {
    MemDisk { sectors: disk.sectors, written: disk.written.clone() }
}

pub fn copy_of(s: &mut Stick) -> ToolsCopy {
    let plan = ToolsPlan::read(s, SECTORS * SECTOR_SIZE as u64).expect("a plan").expect("bundles");
    ToolsCopy::new(plan, FIRST, SECTORS).expect("a copy")
}

pub fn run(s: &mut Stick, sink: &mut dyn BlockSink) -> Result<(), ToolsError> {
    let mut copy = copy_of(s);
    for _ in 0..100_000 {
        if copy.step(s, sink)? == ToolsProgress::Done {
            return Ok(());
        }
    }
    panic!("the copy never ended")
}

pub fn no_list(disk: &MemDisk, why: &str) {
    assert!(disk.read_sectors(FIRST, 1).iter().all(|&b| b == 0), "sector 0 at {why}");
    for records in [newer().records(), older().records()] {
        assert_eq!(served(disk, FIRST, SECTORS, &records), Err(RegionError::Magic), "{why}");
    }
}
