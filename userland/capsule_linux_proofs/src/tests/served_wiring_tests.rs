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

//! The calls served last, from the trap to their handlers: the number and
//! the name of each as the x86_64 table has them, the pid of the page calls
//! across the pid namespace (serve/pid_map.rs, mounted), and the row that
//! routes each. dispatch.rs and the serve tables name every handler of the
//! personality, so no host crate mounts them: their rows are held by their
//! text, and each hands its handler all six arguments, so nothing is chosen
//! in a row that a test of the handler does not reach.

use crate::linux::abi::{errno, name, nr, nr_path as np};
use crate::linux::serve::pid_map::frame_in;
use crate::linux::serve::pid_ns::PidNs;
use nonos_libc::{take_replies, ForeignFrame};

const TABLE: &str = include_str!("../../../capsule_linux/abi/x86_64-syscalls.txt");
const DISPATCH: &str = include_str!("../../../capsule_linux/src/linux/serve/dispatch.rs");
const MEM: &str = include_str!("../../../capsule_linux/src/linux/serve/table/mem.rs");
const PROC: &str = include_str!("../../../capsule_linux/src/linux/serve/table/proc.rs");

/// Every (number, name) row of the x86_64 table.
fn rows() -> impl Iterator<Item = (u64, &'static str)> {
    TABLE.lines().filter_map(|l| {
        let mut cells = l.split(' ');
        Some((cells.next()?.parse().ok()?, cells.next()?))
    })
}

#[test]
fn each_call_has_the_number_and_the_name_linux_gives_it() {
    let number = |name| rows().find(|&(_, n)| n == name).map(|(nr, _)| nr);
    assert_eq!(number("futex_waitv"), Some(nr::FUTEX_WAITV));
    assert_eq!(number("move_pages"), Some(nr::MOVE_PAGES));
    assert_eq!(number("adjtimex"), Some(np::ADJTIMEX));
    assert_eq!(number("clock_adjtime"), Some(np::CLOCK_ADJTIME));
    assert_eq!(name::of(nr::FUTEX_WAITV), b"futex_waitv");
    assert_eq!(name::of(nr::MOVE_PAGES), b"move_pages");
    assert!(rows().count() >= 373);
    for (nr, linux) in rows() {
        let named = name::of(nr);
        assert!(named == b"?" || named == linux.as_bytes(), "{nr} is {linux}");
    }
}

/// One test alone touches the numbering of the family, which is one static.
#[test]
fn the_pid_of_the_page_calls_crosses_the_pid_namespace() {
    take_replies();
    let ns = PidNs::new(100, 200);
    let ask = |call, pid: u64| {
        let frame = ForeignFrame { pid: 200, nr: call, arg0: pid, arg1: 2, ..Default::default() };
        frame_in(&ns, &frame).map(|f| f.args())
    };
    for call in [nr::MOVE_PAGES, nr::MIGRATE_PAGES] {
        assert_eq!(ask(call, 2), Some([200, 2, 0, 0, 0, 0]), "guest 2 is kernel 200, alone");
        assert_eq!(ask(call, 1), Some([100, 2, 0, 0, 0, 0]));
        assert_eq!(ask(call, 0), Some([0, 2, 0, 0, 0, 0]), "the caller");
        assert!(take_replies().is_empty());
        assert_eq!(ask(call, 200), None, "the number of the kernel names no one");
        assert_eq!(take_replies(), [(200, errno::fail(errno::ESRCH))], "and is answered here");
    }
    assert_eq!(ask(nr::MADVISE, 200), Some([200, 2, 0, 0, 0, 0]), "an address is no pid");
}

#[test]
fn each_call_is_routed_to_its_handler_with_all_its_arguments() {
    let waitv = "nr::FUTEX_WAITV => crate::linux::call::futex_waitv(guest, frame.pid, a),";
    assert!(DISPATCH.contains(waitv), "on the calling thread, before the plain tables");
    let pages = "call::mem::move_pages(guest, &guest.regions, guest.pid as u64, a),";
    assert!(MEM.contains(&format!("nr::MOVE_PAGES => {pages}")));
    assert!(PROC.contains("np::ADJTIMEX => call::adjtimex(guest, a),"));
    assert!(PROC.contains("np::CLOCK_ADJTIME => call::clock_adjtime(guest, a),"));
}
