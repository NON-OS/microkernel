// NONOS Operating System (AGPL-3.0-or-later)

/*
 * MkArgs returns the argv of the calling process and of no other. The
 * handler takes no pid: it looks up the process of the calling thread and
 * joins that argv (`args_join::joined`, run here as the kernel runs it). Two
 * processes with different arguments each read back exactly their own.
 */

extern crate alloc;
use alloc::string::{String, ToString};
use alloc::vec::Vec;

#[path = "../../../../src/syscall/microkernel/process/args_join.rs"]
mod args_join;

const HANDLER: &str = include_str!("../../../../src/syscall/microkernel/process/args.rs");
const DISPATCH: &str = include_str!("../../../../src/syscall/microkernel/dispatch/process.rs");

/// The handler as a model: a table of processes, and the caller found by its
/// own pid, the one input the handler has besides the buffer.
fn mk_args(table: &[(u32, Vec<String>)], caller: u32) -> Option<Vec<u8>> {
    table.iter().find(|(pid, _)| *pid == caller).map(|(_, argv)| args_join::joined(argv))
}

fn words(w: &[&str]) -> Vec<String> {
    w.iter().map(|s| s.to_string()).collect()
}

#[test]
fn two_processes_each_read_their_own_arguments() {
    let table = [(7, words(&["shell", "--login"])), (9, words(&["vault", "unlock", "key-123"]))];
    let a = mk_args(&table, 7).unwrap();
    let b = mk_args(&table, 9).unwrap();
    assert_eq!(a, b"shell\0--login");
    assert_eq!(b, b"vault\0unlock\0key-123");
    assert!(!a.windows(7).any(|w| w == b"key-123"), "process 7 never sees the argv of 9");
    assert_eq!(mk_args(&table, 8), None, "a pid with no process reads nothing");
}

#[test]
fn the_handler_takes_no_pid_from_the_caller() {
    let body =
        &HANDLER[HANDLER.find("pub fn sys_args(buf: u64, len: usize)").expect("the signature")..];
    let pid = body.find("let Some(pid) = current_pid() else").expect("the pid of the caller");
    let find = body.find("find_by_pid(pid)").expect("the lookup by that pid");
    let join = body.find("args_join::joined(&pcb.argv.lock())").expect("that argv joined");
    assert!(pid < find && find < join, "caller pid, then its process, then its argv");
    assert_eq!(body.matches("find_by_pid(").count(), 1, "one lookup, by the caller pid");
    let arm = "SYS_ARGS => sys_args(a.a0, a.a1 as usize),";
    assert!(DISPATCH.contains(arm), "only the buffer and its length reach the handler");
}
