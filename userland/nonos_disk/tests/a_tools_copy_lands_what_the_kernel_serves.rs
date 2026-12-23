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

//! A tools partition an installer copies from the stick is the partition
//! the kernel of the installed disk serves: the list it parses against
//! its baked records, each bundle whole under its root (adr/0024, region,
//! "On an installed disk"). The first sector of the list is cleared first,
//! the list written last, its first sector after the rest, and nothing
//! lands outside the region.

#[path = "common/mem_disk.rs"]
mod mem_disk;
#[path = "common/tools_run.rs"]
mod tools_run;
#[path = "common/tools_served.rs"]
mod tools_served;
#[path = "common/tools_stick.rs"]
mod tools_stick;
#[path = "common/tools_target.rs"]
mod tools_target;

use nonos_disk::{ToolsPlan, SECTOR_SIZE};
use nonos_toolchain_bundle::LIST_LEN;
use tools_run::{copy, partition_bytes, FIRST, SECTORS};
use tools_served::served;
use tools_stick::{stick, Stick};
use tools_target::{Op, Target};

fn copied() -> (Stick, Target, (u64, u64)) {
    let mut s = stick();
    let mut t = Target::new(FIRST + SECTORS);
    let progress = copy(&mut s, &mut t).expect("the copy");
    (s, t, progress)
}

#[test]
fn every_bundle_is_served_from_the_copy() {
    let (s, t, _) = copied();
    let names = served(&t.disk, FIRST, SECTORS, &s.records()).expect("the list");
    assert_eq!(names, ["go", "llvm", "rust"]);
}

#[test]
fn the_list_is_cleared_first_and_its_first_sector_written_last() {
    let (_, t, _) = copied();
    let list_sectors = LIST_LEN / SECTOR_SIZE;
    assert_eq!(t.ops[0], Op::Write(FIRST, SECTOR_SIZE));
    assert_eq!(t.ops[1], Op::Flush);
    let writes = t.writes();
    let n = writes.len();
    assert_eq!(writes[n - 1], (FIRST, SECTOR_SIZE));
    assert_eq!(writes[n - 2], (FIRST + 1, (list_sectors - 1) * SECTOR_SIZE));
    let head = t.ops.iter().rposition(|o| *o == Op::Write(FIRST, SECTOR_SIZE)).expect("head");
    assert_eq!(t.ops[head - 1], Op::Flush, "the tail is flushed before the head");
    assert_eq!(t.ops[head + 1], Op::Flush, "the head is flushed before its read-back");
    let list_writes = writes.iter().filter(|w| w.0 < FIRST + list_sectors as u64).count();
    assert_eq!(list_writes, 3, "no bundle write touches the list");
}

#[test]
fn each_bundle_is_flushed_before_it_is_read_back() {
    let (_, t, _) = copied();
    let first_read = t.ops.iter().position(|o| matches!(o, Op::Read(..))).expect("a read");
    assert_eq!(t.ops[first_read - 1], Op::Flush);
    let reads_after_writes =
        t.ops.windows(2).filter(|w| matches!(w[0], Op::Write(..)) && matches!(w[1], Op::Read(..)));
    assert_eq!(reads_after_writes.count(), 0, "no read-back follows a write unflushed");
}

#[test]
fn nothing_lands_outside_the_region() {
    let (mut s, t, _) = copied();
    let plan = ToolsPlan::read(&mut s, partition_bytes()).expect("plan").expect("bundles");
    let end = FIRST + plan.region_len().div_ceil(SECTOR_SIZE as u64);
    for (lba, len) in t.writes() {
        assert!(lba >= FIRST && lba + (len / SECTOR_SIZE) as u64 <= end, "write at {lba}");
    }
    assert!(t.disk.written.keys().all(|&l| l >= FIRST && l < end));
}

#[test]
fn progress_counts_each_body_written_and_read_back() {
    let (s, _, (done, total)) = copied();
    let bodies: u64 = s.records().iter().map(|r| r.body_len).sum();
    assert_eq!((done, total), (2 * bodies, 2 * bodies));
}

#[test]
fn a_stick_with_no_bundle_gives_no_region() {
    let mut s = stick();
    s.files.clear();
    assert!(ToolsPlan::read(&mut s, partition_bytes()).expect("no refusal").is_none());
}
