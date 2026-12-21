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

//! The books as the kernel wires them (ADR 0004, teardown page): `orphan` in
//! process finalize before the pid is let go, the drain at every tick that
//! holds no lock, the check where a pid is handed out, an account made with
//! each process and shared by its threads, the claim with the reserve, the
//! reported free; the holds of the books are in `hold_tests.rs`.

const FINALIZE: &str = include_str!("../../../../src/process/exit/finalize.rs");
const RECLAIM: &str = include_str!("../../../../src/process/exit/reclaim.rs");
const PURGE: &str = include_str!("../../../../src/process/exit/purge.rs");
const BUILD: &str = include_str!("../../../../src/process/core/table/build_pcb.rs");
const STANDING: &str = include_str!("../../../../src/process/core/table/standing.rs");
const THREAD: &str = include_str!("../../../../src/process/core/table/thread_spawn.rs");
const CREATE: &str = include_str!("../../../../src/process/core/table/create.rs");
const KERNEL: &str =
    include_str!("../../../../src/syscall/microkernel/capsule_load/stage/kernel.rs");
const STAGED: &str = include_str!("../../../../src/memory/phys/allocator/staged.rs");
const API: &str = include_str!("../../../../src/memory/phys/allocator/api.rs");

fn at(src: &str, what: &str) -> usize {
    src.find(what).unwrap_or_else(|| panic!("no `{what}`"))
}

#[test]
fn finalize_orphans_the_thread_before_its_pid_is_let_go() {
    let orphan = at(FINALIZE, "capsule_load::stage::orphan(pid);");
    assert!(at(FINALIZE, "release_if_last(pid, false, false)") < orphan);
    assert!(orphan < at(FINALIZE, "PROCESS_TABLE.terminate_process(pid)"));
}

#[test]
fn every_tick_that_holds_no_lock_drains_one_unit() {
    let block = &RECLAIM[RECLAIM.rfind("if holds_no_lock {").expect("the block")..];
    let drain = at(block, "capsule_load::stage::step_dying();");
    assert!(drain < at(block, "}"));
}

#[test]
fn a_pid_handed_out_again_is_checked_and_only_told() {
    let body = &PURGE[at(PURGE, "fn purge_for_new_pid(")..];
    assert!(at(body, "capsule_load::stage::check_reused(pid);") < at(body, "\n}"));
}

#[test]
fn each_process_makes_an_account_and_its_threads_share_it() {
    assert!(BUILD.contains("stage_account: standing.account()?,"));
    assert!(STANDING.contains("self.stage.clone().map_or_else(StageAccount::open, Some)"));
    assert!(STANDING.contains(".ok_or(\"stage tokens spent\")"));
    assert!(STANDING.contains("let stage = Some(Arc::clone(&parent.stage_account));"));
    assert!(THREAD.contains("Standing::thread(caps, workbench, &parent)"));
    assert!(CREATE.contains("Standing::new(caps, workbench)"));
}

/// The run is promised at the claim and claimed from its promise with the
/// reserve kept once, and freed with no zeroing of its own: the books zeroed
/// it a unit at a time.
#[test]
fn the_kernel_claims_from_the_promise_and_frees_the_zeroed_run() {
    assert!(KERNEL.contains("static BOOKS: IrqMutex<Books<PhysPromise>>"));
    assert!(KERNEL.contains("allocator::phys_promise_run(pages.get())"));
    assert!(KERNEL.contains("allocator::phys_claim_promised(pages.get())"));
    assert!(KERNEL.contains("allocator::phys_free_zeroed_reported(start, pages.get())"));
    assert!(KERNEL.contains("allocator::phys_zero_held(at, pages)"), "the zero of the allocator");
    assert!(!KERNEL.contains("FRAME_RESERVE") && !KERNEL.contains("alloc_contiguous_keeping"));
    assert!(STAGED.contains("PhysPromise::new(pages, reserve())"));
    assert!(STAGED.contains("claim_promised(&mut Locked, pages, reserve())"));
}

/// The low water of the idle line falls in every hold of the allocator,
/// after the work of the hold and once the map is set up.
#[test]
fn the_low_water_follows_the_free_count_in_every_hold() {
    let body = &API[at(API, "fn locked_counted<")..];
    let low = at(body, "lower(state, low);");
    assert!(at(body, "let answer = f(state, promised);") < low && low < at(body, "\n}"));
    let lower = &API[at(API, "#[cfg(feature = \"nonos-staged-load\")]\nfn lower(")..];
    assert!(at(lower, "if state.is_initialized() {") < at(lower, "*low = (*low).min(state."));
    assert!(API.contains("Mutex::new((AllocatorState::new(), 0, usize::MAX))"));
    assert!(KERNEL.contains("allocator::phys_low_water()"));
}
