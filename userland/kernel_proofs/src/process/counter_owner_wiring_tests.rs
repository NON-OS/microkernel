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

//! The kernel tables charge, read, claim and free a counter slot only
//! through its owner, so the model in `counter_owner_tests` is the code.

fn at(src: &str, what: &str) -> usize {
    src.find(what).unwrap_or_else(|| panic!("{what:?} not in the kernel source"))
}

#[test]
fn every_charge_and_read_of_the_kernel_tables_asks_the_owner() {
    const COUNTERS: &str = include_str!("../../../../src/process/accounting/counters.rs");
    const TICKS: &str = include_str!("../../../../src/process/scheduler/preemption/proc_ticks.rs");
    for (src, charge, read) in [
        (COUNTERS, "pub fn bump", "pub fn snapshot"),
        (TICKS, "pub fn charge_tick", "pub fn ticks_for"),
    ] {
        for f in [charge, read] {
            let body = &src[at(src, f)..];
            let body = &body[..at(body, "\n}")];
            assert!(body.contains("OWNERS.holds(pid)"), "{f} does not ask the owner");
        }
        let read_body = &src[at(src, read)..];
        let read_body = &read_body[..at(read_body, "\n}")];
        let first_read = at(read_body, ".load(Ordering::Relaxed)");
        assert!(
            at(read_body, "OWNERS.still_holds(pid)") > first_read,
            "{read} does not ask again, fenced, after its read"
        );
        assert!(src.contains("OWNERS.claim(pid, taken"));
        assert!(src.contains("OWNERS.release(pid"));
        assert!(
            !src.contains("% SLOTS]") && !src.contains("% PROC_TICK_SLOTS]"),
            "a slot indexed past the owner"
        );
    }
}

#[test]
fn an_id_claims_its_slots_when_it_is_handed_out_and_frees_them_at_teardown() {
    const PID: &str = include_str!("../../../../src/process/core/table/pid.rs");
    const FINAL: &str = include_str!("../../../../src/process/exit/finalize.rs");
    let chosen = at(PID, "choose_pid(current, pid_taken)");
    assert!(at(PID, "accounting::claim(pid, pid_taken)") > chosen);
    assert!(at(PID, "proc_ticks::claim(pid, pid_taken)") > chosen);
    // Freed once no CPU runs the id, before its pid leaves the table.
    let gone = at(FINAL, "PROCESS_TABLE.terminate_process(pid)");
    assert!(at(FINAL, "proc_ticks::clear(pid)") < gone);
    assert!(at(FINAL, "accounting::clear(pid)") < gone);
}
