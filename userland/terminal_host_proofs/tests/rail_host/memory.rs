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

//! Memory summary figures: in use is the total of the kernel less its free.

use crate::rail::mem::summarize;
use crate::rail::metrics::{Proc, Sample};
use crate::rail::value::Metric;

fn proc_with(pid: u32, mem_kb: u64) -> Proc {
    Proc { pid, mem_kb, ..Proc::EMPTY }
}

#[test]
fn memory_used_is_what_the_kernel_handed_out_not_the_resident_sum() {
    // The processes hold 4.5 MiB of their own; the kernel has handed out 6 GiB.
    let live = [proc_with(1, 4096), proc_with(2, 512), proc_with(3, 0)];
    let m = summarize(&live, 8 * 1024 * 1024, 2 * 1024 * 1024);
    assert_eq!(m.used_kb, Metric::Known(6 * 1024 * 1024));
    let resident: u64 = live.iter().map(|p| p.mem_kb).sum();
    assert_ne!(m.used_kb, Metric::Known(resident), "not the processes' own pages");
    assert_eq!(summarize(&live, 8192, 8192).used_kb, Metric::Known(0), "all free");
}

#[test]
fn a_free_figure_above_the_total_is_no_reading() {
    let m = summarize(&[proc_with(1, 8)], 8192, 9000);
    assert_eq!((m.used_kb, m.total_kb), (Metric::Unknown, Metric::Known(8192)));
}

#[test]
fn an_empty_process_table_is_unknown_memory_rather_than_zero() {
    let m = summarize(&[], 8192, 1024);
    assert_eq!(m.used_kb, Metric::Unknown);
    let s = Sample::EMPTY;
    assert!(s.live().is_empty());
    assert!(s
        .procs
        .iter()
        .all(|p| p.pid == 0 && p.cpu_pct == 0 && p.mem_kb == 0 && p.run_ticks == 0));
    let own = summarize(s.live(), s.mem_total_kb, s.mem_free_kb);
    assert_eq!(own, s.mem, "the empty sample's own memory");
}

#[test]
fn only_swap_has_no_source_at_all() {
    let m = summarize(&[proc_with(1, 8)], 2 * 1024 * 1024, 1024 * 1024);
    assert_eq!(m.total_kb, Metric::Known(2 * 1024 * 1024));
    assert!(m.swap_used_kb == Metric::Unsupported);
}

#[test]
fn an_unreadable_memory_map_leaves_the_total_unmeasured_rather_than_absent() {
    let m = summarize(&[proc_with(1, 8)], 0, 0);
    assert_eq!((m.total_kb, m.used_kb), (Metric::Unknown, Metric::Unknown));
    assert!(m.total_kb != Metric::Unsupported);
}
