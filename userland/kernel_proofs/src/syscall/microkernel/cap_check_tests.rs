// NONOS Operating System (AGPL-3.0-or-later)

/*
 * NKA-2026-005: MkCapCheck answered any valid caller about any pid. Now it
 * answers a caller about its own thread group, about a process it has
 * received a message from, or for a caller ProcStat shows everything to,
 * and refuses the rest. `heard` and `check_gate` run here as the kernel has
 * them; the handler is read for the order: gate first, then the answer.
 */

#[path = "../../../../../src/syscall/microkernel/capability/check_gate.rs"]
mod check_gate;
#[path = "../../../../../src/syscall/microkernel/capability/heard.rs"]
mod heard;

use check_gate::{may_check, Facts};
use heard::{Heard, KEEP};

const HANDLER: &str = include_str!("../../../../../src/syscall/microkernel/capability/handlers.rs");

fn asks(h: &Heard, caller: u32, target: u32) -> bool {
    may_check(&Facts {
        same_group: caller == target,
        heard_from: h.heard(caller, target),
        unredacted: false,
    })
}

#[test]
fn two_processes_a_server_may_check_its_sender_and_the_sender_may_not_check_it() {
    let (server, app) = (40, 77);
    let mut h = Heard::new();
    assert!(!asks(&h, app, server), "an app learns nothing of a server it never heard from");
    assert!(!asks(&h, server, app), "nor the server of an app before a message");
    h.note(server, app);
    assert!(asks(&h, server, app), "the server gates the sender of a request it took");
    assert!(!asks(&h, app, server), "the sender still learns nothing of the server");
    assert!(asks(&h, app, app), "its own group, always");
}

#[test]
fn an_ended_sender_is_forgotten_so_its_pid_reused_is_unknown() {
    let mut h = Heard::new();
    h.note(40, 77);
    h.forget(77);
    assert!(!asks(&h, 40, 77), "a new process given pid 77 starts unknown");
    h.note(40, 78);
    h.forget(40);
    assert!(!h.heard(40, 78), "an ended receiver keeps nothing");
}

#[test]
fn the_kernel_is_no_sender_and_the_list_is_bounded() {
    let mut h = Heard::new();
    h.note(40, 0);
    assert!(!h.heard(40, 0));
    for p in 1..=(KEEP as u32 + 1) {
        h.note(40, 100 + p);
    }
    assert!(!h.heard(40, 101), "the oldest falls out past KEEP");
    assert!(h.heard(40, 100 + KEEP as u32 + 1));
}

#[test]
fn an_unredacted_caller_may_check_anyone() {
    let f = Facts { same_group: false, heard_from: false, unredacted: true };
    assert!(may_check(&f));
}

#[test]
fn the_handler_refuses_before_it_answers() {
    let body = &HANDLER[HANDLER.find("pub fn sys_cap_check(").expect("the handler")..];
    let gate = body.find("check_gate::may_check(&facts)").expect("the gate");
    let answer = body.find("caps::has(target_pid, caps_mask)").expect("the answer");
    assert!(gate < answer, "no answer before the gate");
    assert!(body[gate..answer].contains("return ERRNO_PERM;"), "a refused caller gets EPERM");
}
