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
//! driver end is kept by name apart from the state a start resets and read
//! only from the pid init spawned, a spawn init will not or may not run is
//! an end, and a departure counts only for the driver that held it.

use crate::proofs_8::transport_takeover::text::{between, code, tail};

const CENSUS: &str = include_str!("../../../../../src/hardware/block_device/census.rs");
const SLOT: &str = include_str!("../../../../../src/hardware/block_device/end_slot.rs");
const NOTE: &str = include_str!("../../../../../src/process/exit/end_note.rs");
const LIVE: &str = include_str!("../../../../../src/services/lifecycle/state/liveness.rs");
const MARK: &str = include_str!("../../../../../src/syscall/microkernel/acpi/first_pass.rs");
const WAIT: &str = include_str!("../../../../../src/arch/acpi_capsule.rs");
const DEPART: &str = include_str!("../../../../../src/hardware/broker/acpi/depart.rs");
const RECORD: &str = include_str!("../../../../../src/hardware/broker/acpi/depart_record.rs");
const BLOCK: &str = include_str!("../../../../../src/hardware/block_device/mod.rs");
const WALK: &str = include_str!("../../../../../src/hardware/block_device/boot_loop.rs");
const RUN: &str = include_str!("../../../../../src/userspace/init/capsule_boot/run.rs");
const PLAN: &str = include_str!("../../../../../src/userspace/init/spawn_plan/boot.rs");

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
fn each_group_is_read_into_the_census_rule_whole() {
    let body = between(CENSUS, "pub(super) fn census(", "fn closed()");
    let read =
        "census_of(departed, g.when != When::Unknown, closed, !closed && holds_now(g), at_close)";
    assert!(body.contains(&code(read)), "{body}");
    assert!(code(CENSUS).contains(&code("const _: () = assert!(MAX_GROUPS <= 32,")));
    assert!(code(CENSUS).contains(&code("When::Unknown => false,")), "an unknown driver held");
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
    let (touched, read) =
        (code(SLOT).matches(".end.").count(), code(SLOT).matches(".end.load(").count());
    assert_eq!((touched, read), (2, 1), "an end cleared when read");
    let bind =
        "if rec.pid != 0 && rec.pid == spawned { slot.bound.store(rec.pid, Ordering::Release); }";
    assert_eq!(code(SLOT).matches(&code(bind)).count(), 2, "an end never bound");
    let exit = "write(i, rec, group(i).map_or(0, |g| g.state.pid()));";
    assert!(code(SLOT).contains(&code(exit)), "an exit bound to no pid");
    assert!(code(SLOT).contains(&code("slot.end.store(pack(rec), Ordering::Release);")));
    let believed =
        "if !believed(&rec, spawned, slot.bound.load(Ordering::Acquire)) { return None; }";
    assert!(code(SLOT).contains(&code(believed)), "an end read by its name alone");
    let driver = tail(WALK, "fn driver(");
    let at = |s: &str| driver.find(&code(s)).unwrap_or_else(|| panic!("no {s}"));
    assert!(at("let spawned = g.state.pid();") < at("if g.state.is_alive()"), "read once cleared");
    assert!(at("if g.state.is_alive()") < at("ended(i, spawned)"));
    assert!(!SLOT.contains("lock()"), "the exit path waits on a lock");
    assert!(!LIVE.contains("end_slot") && !LIVE.contains("block_device"));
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

#[test]
fn a_spawn_init_will_not_or_may_not_run_is_the_end_of_its_group() {
    let run = between(RUN, "Err(e) => {", "super::failures::note(e);");
    let ends = "if let Some(left_out) = refusal(e) { \
                crate::hardware::block_device::spawn_refused(state_fn(), left_out); }";
    assert!(run.contains(&code(ends)), "{run}");
    let rule = between(RUN, "fn refusal(e: SpawnError)", "pub(crate) fn restart(");
    let chosen = "E::FeatureDisabled | E::ProfileRefused => Some(true),";
    let trust = "E::NonosIdCertRejected(_) | E::ManifestRejected(_) | E::AttestationRejected \
                 => Some(false),";
    for arm in [chosen, trust, "E::NoPeerList | E::ImageCeiling => Some(false),", "_ => None,"] {
        assert!(rule.contains(&code(arm)), "{arm}");
    }
    assert_eq!(rule.matches("=>").count(), 4, "a passing failure read as a refusal");
    let off = between(PLAN, "capsule_off(name) {", "boot_log::ok(");
    assert!(off.contains(&code("crate::hardware::block_device::spawn_refused(state_fn(), true);")));
    assert!(code(SLOT).contains(&code("group(i).is_some_and(|g| core::ptr::eq(g.state, state))")));
    assert!(BLOCK.contains("pub use end_slot::{driver_ended, spawn_refused};"));
}
