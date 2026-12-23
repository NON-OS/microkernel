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

//! A tools copy over the region of an older release that fails at any one
//! request, a write that lands or is lost with an error, a flush or a
//! read, in any phase from the clear to the read-back of the list, leaves
//! the first sector of the list zero, on a disk that takes the requests
//! after it: the kernel serves nothing from it, old or new. A write lost
//! while answered done is found by a read-back, the clear included, or
//! carried bytes already there. A copy left between any two of its
//! steps leaves that sector zero too, until the step that reads it back.

#[path = "common/mem_disk.rs"]
mod mem_disk;
#[path = "common/tools_fault.rs"]
mod tools_fault;
#[path = "common/tools_over.rs"]
mod tools_over;
#[path = "common/tools_served.rs"]
mod tools_served;
#[path = "common/tools_stick.rs"]
mod tools_stick;

use nonos_disk::{ToolsError, ToolsProgress};
use tools_fault::{Fault, FaultDisk};
use tools_over::{again, copy_of, earlier, newer, no_list, run, FIRST, SECTORS};
use tools_served::served;

#[test]
fn a_copy_failed_at_any_request_leaves_no_list() {
    let older = earlier();
    let mut whole = FaultDisk::new(again(&older), None);
    run(&mut newer(), &mut whole).expect("the copy with no fault");
    let [writes, flushes, reads] = whole.counts;
    assert!(writes > 8 && flushes > 4 && reads > 4, "{:?}", whole.counts);
    let faults = (0..writes)
        .flat_map(|n| [Fault::WriteLands(n), Fault::WriteLost(n), Fault::WriteDropped(n)])
        .chain((0..flushes).map(Fault::Flush))
        .chain((0..reads).map(Fault::Read));
    for fault in faults {
        let mut disk = FaultDisk::new(again(&older), Some(fault));
        match run(&mut newer(), &mut disk) {
            /* A write dropped over the bytes it carried changes nothing. */
            Ok(()) if matches!(fault, Fault::WriteDropped(_)) => {
                let names = served(&disk.disk, FIRST, SECTORS, &newer().records());
                assert_eq!(names.expect("the list"), ["go", "llvm", "rust"], "{fault:?}");
            }
            Ok(()) => panic!("{fault:?} ends the copy"),
            Err(_) => no_list(&disk.disk, &format!("{fault:?}")),
        }
    }
}

#[test]
fn a_copy_left_between_any_two_steps_leaves_no_list() {
    let mut disk = earlier();
    let mut s = newer();
    let mut copy = copy_of(&mut s);
    for step in 0..100_000 {
        if copy.step(&mut s, &mut disk).expect("a step") == ToolsProgress::Done {
            let names = served(&disk, FIRST, SECTORS, &newer().records()).expect("the list");
            assert_eq!(names, ["go", "llvm", "rust"]);
            return;
        }
        no_list(&disk, &format!("after step {step}"));
    }
    panic!("the copy never ended")
}

#[test]
fn a_clear_dropped_by_the_disk_is_found_before_any_body_byte() {
    let mut disk = FaultDisk::new(earlier(), Some(Fault::WriteDropped(0)));
    let mut s = newer();
    let mut copy = copy_of(&mut s);
    let first = copy.step(&mut s, &mut disk);
    assert_eq!(first, Err(ToolsError::Mismatch { lba: FIRST }));
    assert_eq!(disk.counts[0], 2, "the clear, then the clear again; no body");
    no_list(&disk.disk, "a dropped clear");
}
