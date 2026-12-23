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

//! A stick whose region the kernel refuses, or whose bytes do not make the
//! roots it lists, installs no region: the copy stops and the list of the
//! target stays zero. So does a target that reads back other bytes.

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

use nonos_disk::{ToolsCopy, ToolsError, ToolsPlan, ToolsSource, SECTOR_SIZE};
use nonos_toolchain_bundle::RegionError;
use tools_run::{copy, partition_bytes, FIRST, SECTORS};
use tools_served::served;
use tools_stick::stick;
use tools_target::Target;

const EBADMSG: i64 = -74;

/// The copy of `s` and what the target serves after it.
fn run(s: &mut dyn ToolsSource, t: &mut Target) -> (ToolsError, Result<Vec<String>, RegionError>) {
    let err = copy(s, t).expect_err("the copy stops");
    (err, served(&t.disk, FIRST, SECTORS, &stick().records()))
}

#[test]
fn a_bundle_the_kernel_refuses_installs_no_region() {
    let mut s = stick();
    s.refuse = Some((0, 1 << 20, EBADMSG));
    let (err, got) = run(&mut s, &mut Target::new(FIRST + SECTORS));
    assert_eq!(err, ToolsError::Read(0, EBADMSG));
    assert_eq!(got, Err(RegionError::Magic));
}

/// Where the body and the hashes of the bundle `rust` start on the target.
fn rust_sectors() -> (u64, u64) {
    let plan = ToolsPlan::read(&mut stick(), partition_bytes()).expect("plan").expect("some");
    let rust = plan.bundles().iter().find(|b| b.record.name.as_str() == "rust").expect("rust");
    let body = FIRST + rust.start / SECTOR_SIZE as u64;
    (body, body + rust.record.hashes_at().expect("at") / SECTOR_SIZE as u64)
}

#[test]
fn bytes_that_miss_the_listed_root_install_no_region_and_no_hashes() {
    let mut s = stick();
    s.lie = Some((0, 1_500_000));
    let mut t = Target::new(FIRST + SECTORS);
    let (err, got) = run(&mut s, &mut t);
    assert_eq!(err, ToolsError::Root(0));
    assert_eq!(got, Err(RegionError::Magic));
    let (_, hashes) = rust_sectors();
    assert!(t.writes().iter().all(|w| w.0 != hashes), "no hashes written for it");
}

#[test]
fn a_target_that_reads_back_other_bytes_installs_no_region() {
    let (body, hashes) = rust_sectors();
    let chunk = 65_536 / SECTOR_SIZE as u64;
    let in_body = body + 3000;
    for (bad, named) in [(in_body, body + 3000 / chunk * chunk), (hashes + 1, hashes + 1)] {
        let mut t = Target::new(FIRST + SECTORS);
        t.corrupt = Some(bad);
        let (err, got) = run(&mut stick(), &mut t);
        assert_eq!(err, ToolsError::Mismatch { lba: named });
        assert_eq!(got, Err(RegionError::Magic));
    }
}

#[test]
fn a_list_that_reads_back_other_bytes_fails_the_copy() {
    let mut t = Target::new(FIRST + SECTORS);
    t.corrupt = Some(FIRST);
    assert_eq!(copy(&mut stick(), &mut t), Err(ToolsError::Mismatch { lba: FIRST }));
    let got = served(&t.disk, FIRST, SECTORS, &stick().records());
    assert_eq!(got, Err(RegionError::Magic), "the first sector of the list zeroed again");
}

#[test]
fn a_flush_that_fails_after_the_list_leaves_no_list() {
    let mut whole = Target::new(FIRST + SECTORS);
    copy(&mut stick(), &mut whole).expect("the copy");
    let flushes = whole.ops.iter().filter(|o| matches!(o, tools_target::Op::Flush)).count();
    let mut t = Target::new(FIRST + SECTORS);
    t.flushes_left = Some(flushes - 1);
    assert_eq!(copy(&mut stick(), &mut t), Err(ToolsError::Sink(nonos_disk::SinkError(-5))));
    let got = served(&t.disk, FIRST, SECTORS, &stick().records());
    assert_eq!(got, Err(RegionError::Magic));
}

#[test]
fn a_copy_that_failed_answers_its_error_and_writes_nothing_more() {
    let mut s = stick();
    s.lie = Some((0, 1_500_000));
    let plan = ToolsPlan::read(&mut s, partition_bytes()).expect("plan").expect("some");
    let mut copy = ToolsCopy::new(plan, FIRST, SECTORS).expect("copy");
    let mut t = Target::new(FIRST + SECTORS);
    let err = (0..100_000).find_map(|_| copy.step(&mut s, &mut t).err()).expect("an error");
    s.lie = None;
    let ops = t.ops.len();
    for _ in 0..64 {
        assert_eq!(copy.step(&mut s, &mut t), Err(err));
    }
    assert_eq!(t.ops.len(), ops, "nothing touched after the error");
}
