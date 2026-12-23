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

//! The rows the process manager holds before each paint are the processes
//! the kernel table lists, pid for pid: after a process ends, one starts,
//! one ends as another starts, and a table the kernel will not give.

use nonos_libc::slice::bytes::proc_stat_into;
use nonos_libc::{ProcStatEntry, ProcStatHeader};
use processes_screen_proofs::pm::State;

const HEADER: usize = core::mem::size_of::<ProcStatHeader>();
const ENTRY: usize = core::mem::size_of::<ProcStatEntry>();

/// The pids the kernel table lists now, sorted.
fn table() -> Vec<u32> {
    let mut buf = vec![0u8; HEADER + 256 * ENTRY];
    let n = proc_stat_into(&mut buf[..]);
    let mut pids: Vec<u32> = (0..n.max(0) as usize)
        .map(|i| {
            let at = HEADER + i * ENTRY;
            u32::from_le_bytes([buf[at], buf[at + 1], buf[at + 2], buf[at + 3]])
        })
        .collect();
    pids.sort_unstable();
    pids
}

/// The pids of the rows held for the next frame, sorted.
fn rows(s: &mut State) -> Vec<u32> {
    s.sync_rows();
    let mut pids: Vec<u32> = s.rows.iter().map(|r| r.pid).collect();
    pids.sort_unstable();
    pids
}

/// nonos-settings on the demo machine, and a pid it does not list.
const SETTINGS: u32 = 52;
const NEW: u32 = 4242;

#[test]
fn the_rows_are_the_table_before_and_after_each_change() {
    let mut s = State::new();
    assert!(!table().is_empty());
    assert_eq!(rows(&mut s), table(), "the first frame");
    nonos_libc::gone::end(SETTINGS);
    assert!(!table().contains(&SETTINGS));
    assert_eq!(rows(&mut s), table(), "after pid {SETTINGS} ended");
    nonos_libc::gone::start(NEW);
    assert!(table().contains(&NEW));
    assert_eq!(rows(&mut s), table(), "after pid {NEW} started");
}

#[test]
fn a_swap_of_one_pid_for_another_is_held_too() {
    let mut s = State::new();
    let before = rows(&mut s);
    nonos_libc::gone::end(SETTINGS);
    nonos_libc::gone::start(NEW);
    assert_eq!(table().len(), before.len(), "as many processes");
    assert_eq!(rows(&mut s), table());
}

#[test]
fn a_table_the_kernel_will_not_give_holds_no_rows() {
    let mut s = State::new();
    assert!(!rows(&mut s).is_empty());
    nonos_libc::gone::refuse();
    assert!(rows(&mut s).is_empty());
}
