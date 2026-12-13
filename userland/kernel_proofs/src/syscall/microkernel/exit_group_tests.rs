// NONOS Operating System (AGPL-3.0-or-later)

/*
 * MkExitGroup ends the whole thread group of the caller from any thread, the
 * leader among the members it ends, so a leader held in a long call no
 * longer keeps the process alive after another thread asks it to end. The
 * member choice is `fault_select::ends`, run here as the kernel has it; the
 * route from the number to the group teardown is read from the sources.
 */

#[path = "../../../../../src/process/exit/fault_select.rs"]
mod fault_select;

const DISPATCH: &str = include_str!("../../../../../src/syscall/microkernel/dispatch/process.rs");
const EXIT: &str = include_str!("../../../../../src/syscall/microkernel/process.rs");
const GROUP: &str = include_str!("../../../../../src/process/exit/group_exit.rs");
const FAULT: &str = include_str!("../../../../../src/process/exit/fault_group.rs");
const NUMBERS: &str = include_str!("../../../../../src/syscall/microkernel/numbers/ipc_process.rs");
const DEFS: &str = concat!(
    include_str!("../../../../../src/syscall/numbers/defs.rs"),
    include_str!("../../../../../src/syscall/numbers/defs_more.rs"),
    include_str!("../../../../../src/syscall/numbers/defs_last.rs"),
);
const REGISTRY: &str = include_str!("../../../../../src/syscall/abi/registry/mk.rs");
const CAPS: &str = include_str!("../../../../../src/syscall/contract/cap_table/mk.rs");

#[test]
fn a_thread_that_is_not_the_leader_ends_the_leader_too() {
    // Group 10: leader 10, threads 11 and 12; 11 calls MkExitGroup.
    let (tgid, caller) = (10, 11);
    assert!(fault_select::ends(10, 10, true, caller, tgid), "the leader is ended");
    assert!(fault_select::ends(12, 10, true, caller, tgid), "a sibling is ended");
    assert!(!fault_select::ends(11, 10, true, caller, tgid), "the caller ends last, itself");
    assert!(!fault_select::ends(13, 13, true, caller, tgid), "another process is untouched");
    assert!(!fault_select::ends(12, 10, false, caller, tgid), "a member already gone is skipped");
}

#[test]
fn the_number_reaches_the_group_teardown() {
    assert!(NUMBERS.contains("pub const SYS_EXIT_GROUP: u64 = tag4(b\"MEXG\");"));
    assert!(DEFS.contains("MkExitGroup = crate::syscall::abi::tag4(b\"MEXG\"),"));
    assert!(REGISTRY.contains("e(b\"MEXG\", SyscallNumber::MkExitGroup, \"MkExitGroup\"),"));
    assert!(CAPS.contains("SyscallNumber::MkExit\n        | SyscallNumber::MkExitGroup"));
    let arm = "SYS_EXIT | SYS_EXIT_GROUP => sys_exit(a.a0 as i32, nr == SYS_EXIT_GROUP),";
    assert!(DISPATCH.contains(arm), "MkExitGroup shares the MkExit arm with group set");
    let body = &EXIT[EXIT.find("pub fn sys_exit(").unwrap()..];
    let group = body.find("end_group_on_exit(code)").expect("the group path");
    let thread = body.find("exit_and_yield(code, false)").expect("the thread path");
    assert!(group < thread, "group set never reaches the one-thread exit");
    let exit = &GROUP[GROUP.find("pub fn end_group_on_exit(").unwrap()..];
    assert!(exit.contains("end_group(code, false, code)"), "status code, not by a signal");
}

#[test]
fn the_shared_teardown_ends_every_member_then_the_caller() {
    let body = &FAULT[FAULT.find("pub(super) fn end_group(").unwrap()..];
    let members = body.find("super::teardown::teardown(t, status, by_signal);").unwrap();
    let last = body.find("super::exit_and_yield(status, by_signal)").unwrap();
    assert!(members < last, "the other members go first, the caller last");
    assert!(body.contains("ends(p.pid, p.thread_group_id(), live(&p.state), pid, tgid)"));
    // Until no member is left, so a thread started mid-exit is ended too.
    assert!(body.contains("if rest.is_empty() {\n            break;"));
}
