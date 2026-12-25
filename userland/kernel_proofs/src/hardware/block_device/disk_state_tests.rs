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
//! (src/hardware/block_device/disk_record.rs, disk_state.rs, served by
//! syscall/microkernel/install_source_records.rs): it reports and never
//! decides, a head that could not be read is waiting and never kept,
//! saving off is held once said, and the record keeps no disk.

use super::disk_record::{last_of, latched, record, state_of, DiskOff, DiskState, KIND_DISK_STATE};
use super::verdict::Verdict;
use crate::proofs_8::transport_takeover::text::{between, code};

const STATE: &str = include_str!("../../../../../src/hardware/block_device/disk_state.rs");
const WALK: &str = include_str!("../../../../../src/hardware/block_device/boot_loop.rs");
const SETTLE: &str = include_str!("../../../../../src/hardware/block_device/settle.rs");
const RECORDS: &str =
    include_str!("../../../../../src/syscall/microkernel/install_source_records.rs");
const KEEPING: &str = include_str!("../../../../../src/security/zerostate/keep.rs");
const LIBC: &str = include_str!("../../../../../userland/libc/src/install_source.rs");

const OFF: [DiskOff; 4] =
    [DiskOff::Differs, DiskOff::DriverEnded, DiskOff::NoPlaces, DiskOff::Departed];

#[test]
fn the_record_is_four_bytes_the_desktop_reads_alike() {
    assert_eq!(KIND_DISK_STATE, 0x102);
    assert!(LIBC.contains("pub const INSTALL_SOURCE_DISK_STATE: u64 = 0x102;"));
    assert_eq!(record(DiskState::Waiting), [1, 0, 0, 0]);
    assert_eq!(record(DiskState::Kept), [1, 1, 0, 0]);
    assert_eq!(record(DiskState::NoBoot), [1, 3, 0, 0]);
    for (off, why) in OFF.into_iter().zip(1..) {
        assert_eq!(record(DiskState::Off(off)), [1, 2, why, 0], "{off:?}");
    }
}

#[test]
fn the_kept_verdict_comes_first_and_a_failed_disk_is_never_shown_kept() {
    let ends = [DiskState::Waiting, DiskState::NoBoot, DiskState::Off(DiskOff::DriverEnded)];
    for last in ends.map(last_of) {
        assert_eq!(state_of(Some(Verdict::Failed), last), DiskState::Off(DiskOff::Differs));
        for v in [Verdict::Agrees, Verdict::Foreign, Verdict::Unchecked] {
            assert_eq!(state_of(Some(v), last), DiskState::Kept, "{v:?}");
        }
    }
    let more = [DiskState::Off(DiskOff::NoPlaces), DiskState::Off(DiskOff::Departed)];
    for s in ends.into_iter().chain(more) {
        assert_eq!(state_of(None, last_of(s)), s, "{s:?}");
    }
    assert_eq!(state_of(None, last_of(DiskState::Kept)), DiskState::Waiting, "no verdict");
}

#[test]
fn saving_off_once_noted_is_never_taken_back() {
    let all = [DiskState::Waiting, DiskState::NoBoot].into_iter().chain(OFF.map(DiskState::Off));
    for next in all.clone() {
        for off in OFF.into_iter().skip(1) {
            let held = last_of(DiskState::Off(off));
            assert_eq!(latched(held, last_of(next)), held, "{off:?} then {next:?}");
        }
        for prev in [DiskState::Waiting, DiskState::NoBoot] {
            assert_eq!(latched(last_of(prev), last_of(next)), last_of(next), "{prev:?} {next:?}");
        }
    }
}

#[test]
fn every_walk_is_noted_and_a_disk_found_waits_on_its_keep() {
    let walk = between(WALK, "pub(super) fn walk() -> Outcome {", "fn steps()");
    assert_eq!(walk, code("pub(super) fn walk() -> Outcome { let end = steps(); super::disk_state::note(&end); end }"));
    let note = code(STATE);
    let waits = [
        "Outcome::Match(_) | Outcome::Pending(_) => DiskState::Waiting,",
        "Outcome::NoBootDisk(Some(_)) => DiskState::Waiting,",
    ];
    for w in waits {
        assert!(note.contains(&code(w)), "{w}: a disk not kept yet shown settled");
    }
    assert!(note.contains(&code("Outcome::NoBootDisk(None) => DiskState::NoBoot,")));
    assert!(note.contains(&code("Outcome::Caller(_) => return,")));
    let set = "|p| Some(latched(p, next))";
    assert!(note.contains(&code(set)), "saving off taken back");
    assert!(note.contains(&code("state_of(verdict(), LAST.load(Ordering::Acquire))")));
    let left =
        "Other::Wait | Other::Leave => { super::disk_state::left(); Err(BlockDeviceError::Dead) }";
    assert!(code(SETTLE).contains(&code(left)), "a disk never kept shown waiting");
    assert!(note.contains(&code("pub(super) fn left() { set(DiskState::NoBoot); }")));
    assert!(!STATE.contains("uptime") && !STATE.contains("timestamp"), "a clock decides");
}

#[test]
fn the_record_keeps_no_disk_and_keeping_is_untouched() {
    let serve = "return Some(serve(&disk_record(disk_state()), offset, out_ptr, out_len));";
    let asked = between(RECORDS, "if kind == u64::from(KIND_DISK_STATE) {", "(kind == u64");
    assert_eq!(
        asked,
        code(&format!("if kind == u64::from(KIND_DISK_STATE) {{ {serve} }}")),
        "the record keeps a disk"
    );
    assert!(!KEEPING.contains("disk_state"), "the data volume decided by the display");
}
