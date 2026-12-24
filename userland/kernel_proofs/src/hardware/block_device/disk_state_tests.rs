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

//! Where the boot disk rule stands, for the desktop
//! (src/hardware/block_device/disk_state.rs, served by
//! syscall/microkernel/install_source_records.rs): it reports and never
//! decides, a head that could not be read is waiting and never kept, and
//! the data volume still asks keeping() alone.

use super::disk_record as s;
use crate::proofs_8::transport_takeover::text::{between, code};

const STATE: &str = include_str!("../../../../../src/hardware/block_device/disk_state.rs");
const WALK: &str = include_str!("../../../../../src/hardware/block_device/boot_loop.rs");
const RECORDS: &str =
    include_str!("../../../../../src/syscall/microkernel/install_source_records.rs");
const KEEPING: &str = include_str!("../../../../../src/security/zerostate/keep.rs");
const LIBC: &str = include_str!("../../../../../userland/libc/src/install_source.rs");

#[test]
fn the_record_is_four_bytes_the_desktop_reads_alike() {
    assert_eq!(s::KIND_DISK_STATE, 0x102);
    assert!(LIBC.contains("pub const INSTALL_SOURCE_DISK_STATE: u64 = 0x102;"));
    assert_eq!(s::disk_state_record(s::WAITING, s::WHY_NONE), [1, 0, 0, 0]);
    assert_eq!(s::disk_state_record(s::KEPT, s::WHY_NONE), [1, 1, 0, 0]);
    assert_eq!(s::disk_state_record(s::NO_BOOT, s::WHY_NONE), [1, 3, 0, 0]);
    let whys = [s::WHY_DIFFERS, s::WHY_DRIVER_ENDED, s::WHY_NO_PLACES, s::WHY_DEPARTED];
    assert_eq!(whys, [1, 2, 3, 4], "the desktop reads these codes");
    for why in whys {
        assert_eq!(s::disk_state_record(s::OFF, why), [1, 2, why, 0]);
    }
}

#[test]
fn every_walk_is_noted_and_a_boot_disk_found_waits_on_its_keep() {
    let walk = between(WALK, "pub(super) fn walk() -> Outcome {", "fn steps()");
    assert_eq!(walk, code("pub(super) fn walk() -> Outcome { let end = steps(); super::disk_state::note(&end); end }"));
    let note = code(STATE);
    assert!(
        note.contains(&code("Outcome::Match(_) | Outcome::Pending(_) => WAITING,")),
        "a head unread is kept"
    );
    assert!(note.contains(&code("Outcome::Caller(_) => return,")));
    let derived = "match verdict() { Some(Verdict::Failed) => DiskState::Off(DiskOff::Differs), \
                   Some(Verdict::Agrees | Verdict::Foreign | Verdict::Unchecked) => DiskState::Kept,";
    assert!(note.contains(&code(derived)), "saving shown on for a failed disk");
    assert!(!STATE.contains("uptime") && !STATE.contains("timestamp"), "a clock decides");
}

#[test]
fn the_record_runs_no_pass_and_keeping_is_untouched() {
    let record = between(RECORDS, "fn disk_state_record()", "pub(super) fn serve(");
    assert!(!record.contains("selected") && !record.contains("boot_disk"), "{record}");
    assert!(record.contains(&code("match disk_state() {")));
    assert!(!KEEPING.contains("disk_state"), "the data volume decided by the display");
}
