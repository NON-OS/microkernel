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

//! What the process table shows (capsule_process_manager pm/state/filter.rs):
//! the Privileged filter keeps a process holding any sensitive capability and
//! nothing else; a filter and a search both narrow the rows, neither alone;
//! and the selected row is found by its pid, not by its place.

use nonos_libc::PROC_NAME_LEN;
use processes_screen_proofs::pm::security::sensitive::ADMIN;
use processes_screen_proofs::pm::{Filter, Row, State};

fn row(pid: u32, name: &[u8], caps: u64) -> Row {
    let mut n = [0u8; PROC_NAME_LEN];
    n[..name.len()].copy_from_slice(name);
    Row {
        pid,
        ppid: 1,
        name: n,
        name_len: name.len() as u8,
        state: 2,
        priority: 0,
        caps,
        mem_kb: 0,
        mapped_kb: 0,
        vma_count: 0,
        cpu_pct: 0,
        user_pct: 0,
        uptime_ms: 0,
        syscalls: 0,
        ipc_tx: 0,
        ipc_rx: 0,
        faults: 0,
        switches: 0,
        sysc_ps: 0,
        ipc_ps: 0,
        fault_ps: 0,
    }
}

fn state() -> State {
    let mut s = State::new();
    s.rows = vec![row(7, b"app.files", ADMIN), row(8, b"app.city", 0), row(9, b"app.store", ADMIN)];
    s.flagged.clear();
    s
}

fn shown(s: &State) -> Vec<u32> {
    s.filtered().iter().map(|r| r.pid).collect()
}

#[test]
fn the_privileged_filter_keeps_only_holders_of_a_sensitive_capability() {
    assert!(Filter::Elevated.keep(&row(7, b"x", ADMIN), &[], 0));
    assert!(!Filter::Elevated.keep(&row(8, b"x", 0), &[], 0));
}

#[test]
fn a_filter_and_a_search_both_narrow_the_rows() {
    let mut s = state();
    s.set_filter(Filter::Elevated);
    assert_eq!(shown(&s), [7, 9], "the filter alone");
    for &c in b"city" {
        s.push_char(c);
    }
    assert_eq!(shown(&s), [] as [u32; 0], "city matches the search, not the filter");
    s.clear_query();
    for &c in b"store" {
        s.push_char(c);
    }
    assert_eq!(shown(&s), [9], "both");
}

#[test]
fn the_selected_row_is_found_by_its_pid() {
    let mut s = state();
    s.selected_pid = 9;
    assert_eq!(s.selected_row().map(|r| r.pid), Some(9));
    s.selected_pid = 4242;
    assert!(s.selected_row().is_none(), "a pid no longer listed");
}
