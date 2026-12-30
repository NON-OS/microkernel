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

//! Every end of a process says what ended it (process/exit/end_said_rule.rs),
//! and a user fault says where it was before it (arch/trap/contract/
//! fault_said_rule.rs): an OCaml case that ended its runner left no word.

use super::end_said_rule::{by, is_process, line, By};
use super::fault_said_rule::{line as fault_line, page, STACK_REACH};

const TEARDOWN: &str = include_str!("../../../src/process/exit/teardown.rs");
const SAID: &str = include_str!("../../../src/process/exit/end_said.rs");
const POLICY: &str = include_str!("../../../src/arch/trap/contract/policy.rs");
const FAULT_SAID: &str = include_str!("../../../src/arch/trap/contract/fault_said.rs");

#[test]
fn who_ended_a_process_is_read_from_the_running_thread() {
    assert_eq!(by(9, 9, Some(9), 9), By::Itself);
    assert_eq!(by(9, 0, Some(9), 0), By::Itself, "a leader of group 0");
    assert_eq!(by(9, 9, Some(12), 9), By::Thread(12), "a thread of its group");
    assert_eq!(by(9, 9, Some(40), 40), By::Other(40));
    assert_eq!(by(9, 9, None, 0), By::Kernel);
    assert_eq!(by(9, 9, Some(0), 0), By::Kernel);
    assert!(is_process(9, 9) && is_process(9, 0) && !is_process(12, 9));
}

#[test]
fn an_exit_of_nothing_still_says_a_line() {
    let l = line("tool.ocaml-test", 0xd0, 0, false, By::Itself, "");
    assert_eq!(l, "[END] tool.ocaml-test pid 0xd0: exit 0");
    let l = line("tool.ocaml-test", 0xd0, 0, false, By::Thread(0xe2), "");
    assert!(l.ends_with("exit 0, asked by its thread pid 0xe2"), "{l}");
}

#[test]
fn signals_kills_and_group_ends_are_told_apart() {
    assert!(line("a", 1, 139, true, By::Itself, "")
        .ends_with("signal 11, a fault of its own or a kill it asked"));
    assert!(
        line("a", 1, 137, true, By::Other(5), "init").ends_with("signal 9, killed by pid 0x5 init")
    );
    assert!(line("a", 1, 139, true, By::Thread(3), "")
        .ends_with("signal 11, its group ended by its thread pid 0x3"));
    assert!(line("a", 1, 137, true, By::Kernel, "").ends_with("signal 9, by the kernel"));
    assert!(line("a", 1, 0, true, By::Thread(3), "").ends_with("status 0, ended with its group"));
    assert!(line("a", 1, -12, false, By::Other(5), "init")
        .ends_with("status -12, given by pid 0x5 init"));
}

#[test]
fn a_fault_below_the_stack_pointer_reads_as_on_the_stack() {
    let w = page("write", false, 0x7000_0000 - 64, 0x7000_0000);
    assert_eq!(w, "write of no page at 0x6fffffc0, 64 bytes below its stack pointer");
    assert!(!page("read", true, 0x1000, 0x7000_0000).contains("stack"), "far from it");
    assert!(!page("read", false, 0x7000_1000, 0x7000_0000).contains("stack"), "above it");
    assert!(page("read", false, 0x7000_0000 - STACK_REACH, 0x7000_0000).contains("below"));
    let l = fault_line("tool.x", 0x40, 0x41, &w, 0x1234, 0x7000_0000, 11);
    assert!(l.starts_with("[FAULT] tool.x pid 0x40 thread 0x41: write of no page"), "{l}");
    assert!(l.ends_with("rip 0x1234 rsp 0x70000000; ends with signal 11"), "{l}");
    assert!(!fault_line("tool.x", 0x40, 0x40, "x", 1, 2, 11).contains("thread"));
}

#[test]
fn both_lines_are_said_where_every_end_and_every_user_fault_pass() {
    let note = TEARDOWN.find("super::end_note::note(pid, exit_code, by_signal);").expect("note");
    let said = TEARDOWN.find("super::end_said::say(pcb, exit_code, by_signal);").expect("said");
    let zombie =
        TEARDOWN.find("*pcb.state.lock() = ProcessState::Zombie(exit_code);").expect("zombie");
    assert!(note < said && said < zombie, "said before the process is a zombie");
    assert!(SAID.contains("cfg!(feature = \"capsule-serial-debug\")"), "development kernels alone");
    assert!(SAID.contains("pcb.name.try_lock()"), "never waits on a name");
    let fault =
        POLICY.find("super::fault_said::say(frame, kind, cause, signo);").expect("fault line");
    let end = POLICY.find("crate::process::terminate_process_on_fault(signo)").expect("end");
    assert!(fault < end, "said before the process ends on it");
    assert!(FAULT_SAID.contains("cfg!(feature = \"capsule-serial-debug\")"));
    assert!(FAULT_SAID.contains("pcb.name.try_lock()"), "never waits on a name");
}
