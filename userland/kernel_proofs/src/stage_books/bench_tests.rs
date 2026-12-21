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

//! The boot benchmark of the stage table (ADR 0004, alloc page, and C3 of
//! the fourth review): it reads the bounds of the allocator itself, times
//! the zero and the free the books call and the longest hold of a search,
//! and times the wait of a page fault on a second CPU behind the searcher
//! once the other CPUs run, held to the 128 microseconds C3 accepted.

const SUITE: &str = "../../src/sys/bench/suite/";

fn read(path: &str) -> String {
    std::fs::read_to_string(format!("{}/{path}", env!("CARGO_MANIFEST_DIR")))
        .unwrap_or_else(|_| panic!("{path}"))
}

#[test]
fn the_benchmark_times_what_the_books_call_with_the_bounds_of_the_allocator() {
    let (bench, search) =
        (read(&format!("{SUITE}stage_masked.rs")), read(&format!("{SUITE}stage_masked_search.rs")));
    let map = read(&format!("{SUITE}stage_masked_map.rs"));
    let timed = read("../../src/memory/phys/allocator/timed.rs");
    assert!(map.contains("RUN_MAX") && search.contains("SCAN_WORDS"));
    for (text, name) in [(&map, "RUN_MAX"), (&search, "SCAN_WORDS")] {
        assert!(!text.contains(&format!("const {name}")), "{name} copied");
    }
    assert!(bench.contains("measure(ITERATIONS, || zeroed &= phys_zero_held(at, UNIT_PAGES))"));
    assert!(search.contains("let report = phys_free_zeroed_reported(addr, frames);"));
    assert!(search.contains("let (claimed, ticks, _) = phys_claim_timed(run);"));
    assert!(search.contains("longest = longest.max(ticks);"));
    assert!(timed
        .contains("self.longest = self.longest.max(read_time_counter().saturating_sub(start));"));
    assert!(timed.contains("super::keeping::claim_keeping(&mut timed, pages, reserve, 0)"));
    assert!(timed.contains("self.holds = self.holds.saturating_add(1);"));
    assert!(!search.contains("b\"stage_fault_wait\"") && !search.contains("derived"));
}

#[test]
fn the_fault_wait_is_timed_on_a_second_cpu_behind_the_searcher_after_smp_start() {
    let wait = read(&format!("{SUITE}stage_fault_wait.rs"));
    let at = |s: &str| wait.find(s).unwrap_or_else(|| panic!("no {s}"));
    assert!(wait.contains("const BOUND_US: u64 = YIELD_EVERY as u64 * HOLD_US;"));
    assert!(wait.contains("assert!(BOUND_US == 128, \"the bound C3 accepted\")"));
    let take = at("let frame = phys_allocate_frame(AllocFlags::EMPTY);");
    assert!(at("let start = read_time_counter();") < take);
    assert!(
        take < at(
            "LONGEST.fetch_max(read_time_counter().saturating_sub(start), Ordering::AcqRel);"
        )
    );
    let queued =
        at("crate::smp::ipi::call_on_cpu(cpu, probe, 0).is_ok() && wait_for(&READY, until)");
    let searched = at("let (claimed, _, holds) = phys_claim_timed(run);");
    assert!(searched < at("fewest = fewest.min(holds);"));
    // Never a figure on a window shorter than the bound describes.
    assert!(wait.contains("&& fewest >= u64::from(YIELD_EVERY);"));
    assert!(wait.contains("l.str(b\" holds_per_search=\").dec(fewest).end();"));
    assert!(at("let kept = fragment(run);") < queued && queued < searched);
    assert!(searched < at("STOP.store(true, Ordering::Release);"));
    assert!(wait.contains("verdict(b\"stage_fault_wait\", b\"max_ns\", wait, BOUND_US);"));
    let init = read("../../src/kernel_core/init/entry/microkernel_init.rs");
    let smp = init.find("start_secondary::start_secondary_cpus();").expect("the SMP start");
    assert!(
        smp < init.find("crate::sys::bench::suite::run_after_smp();").expect("the row after it")
    );
    assert!(read(&format!("{SUITE}mod.rs"))
        .contains("stage_fault_wait::run(crate::arch::time_counter_hz());"));
}
