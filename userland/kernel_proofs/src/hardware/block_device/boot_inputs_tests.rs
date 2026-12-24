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

//! What the boot disk walk reads, out of the kernel source: the census
//! closes only once the ACPI first pass is done or cannot come, each
//! driver end is kept by name apart from the state a start resets, a
//! departure counts only for the driver that held it.

use crate::proofs_8::transport_takeover::text::{between, code};

const CENSUS: &str = include_str!("../../../../../src/hardware/block_device/census.rs");
const SLOT: &str = include_str!("../../../../../src/hardware/block_device/end_slot.rs");
const NOTE: &str = include_str!("../../../../../src/process/exit/end_note.rs");
const LIVE: &str = include_str!("../../../../../src/services/lifecycle/state/liveness.rs");
const MARK: &str = include_str!("../../../../../src/syscall/microkernel/acpi/first_pass.rs");
const WAIT: &str = include_str!("../../../../../src/arch/acpi_capsule.rs");
const DEPART: &str = include_str!("../../../../../src/hardware/broker/acpi/depart.rs");
const RECORD: &str = include_str!("../../../../../src/hardware/broker/acpi/depart_record.rs");
const BLOCK: &str = include_str!("../../../../../src/hardware/block_device/mod.rs");

#[test]
fn the_census_closes_only_when_the_table_is_whole() {
    let mark = between(MARK, "if mark() {", "0\n}");
    assert!(mark.contains("crate::hardware::block_device::census_close();"), "{mark}");
    let wait = code(WAIT);
    let x86 = "super::x86_64::acpi::first_pass_wait::wait(spawned); \
               #[cfg(target_arch = \"x86_64\")] \
               crate::hardware::block_device::census_wait_over(spawned);";
    assert!(wait.contains(&code(x86)), "closed before the first pass wait ends");
    let over = "if !spawned || crate::hardware::broker::acpi::first_pass::done() \
                { return census_close(); } WAIT_OVER.store(true, Ordering::Release);";
    assert!(code(CENSUS).contains(&code(over)));
    let lazy = "if !CLOSED.load(Ordering::Acquire) && WAIT_OVER.load(Ordering::Acquire) \
                && !acpi_alive() { census_close(); }";
    assert!(code(CENSUS).contains(&code(lazy)), "a dead capsule leaves the census open");
    let callers = [MARK, WAIT, CENSUS].iter().map(|t| t.matches("census_close()").count());
    assert_eq!(callers.sum::<usize>(), 5, "another close");
}

#[test]
fn a_group_not_seen_before_the_close_is_open_not_absent() {
    let open = "if !closed() { return if holds_now(g) { Census::Present } else { Census::Open }; }";
    assert!(code(CENSUS).contains(&code(open)), "an open census read as absent");
    let absent = "if AT_CLOSE.load(Ordering::Acquire) & bit(i) == 0 { return Census::Absent; }";
    let body = between(CENSUS, "pub(super) fn census(", "fn closed()");
    assert!(body.find(&code(open)) < body.find(&code(absent)));
    assert_eq!(body.matches("Census::Absent").count(), 1);
}

#[test]
fn every_driver_end_is_kept_by_name_and_no_start_clears_it() {
    let note = code(NOTE);
    let record =
        "crate::hardware::block_device::driver_ended(name.as_str(), pid, status, by_signal);";
    let at = note.find(&code(record)).expect("the end is not recorded");
    assert!(at < note.find(&code("if !told(")).expect("told"), "only told ends recorded");
    assert!(note.find("pcb.name.try_lock()").expect("name") < at);
    assert_eq!(SLOT.matches(".end.store(").count(), 1, "an end cleared");
    assert!(
        code(SLOT).contains(&code("slot.end.store(VALID | signal | status, Ordering::Release);"))
    );
    assert!(!SLOT.contains("lock()"), "the exit path waits on a lock");
    assert!(!LIVE.contains("end_slot") && !LIVE.contains("block_device"));
    assert!(BLOCK.contains("pub use end_slot::driver_ended;"));
}

#[test]
fn a_departure_counts_only_for_the_driver_that_held_it() {
    let gone = "let gone = table::remove(id); \
                gone.map(|r| census_departed(classify_device(&r), holder));";
    assert!(code(DEPART).contains(&code(gone)), "a PCI departure unmarked");
    assert!(code(RECORD).contains(&code(gone)), "a platform departure unmarked");
    assert!(code(CENSUS).contains(&code("if serves && g.state.pid() == pid {")));
    let holder = "let Some(pid) = holder.filter(|&p| p != 0) else { return };";
    assert!(code(CENSUS).contains(&code(holder)), "an unheld departure counts");
}
