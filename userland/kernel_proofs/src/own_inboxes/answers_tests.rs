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

//! A capsule's calls are answered in an inbox of its own, never in the one
//! the kernel empties while it waits on that capsule: usb_msc asks xhci for
//! a transfer while the kernel waits on usb_msc for the read.

use std::collections::{HashMap, VecDeque};

use super::answers_name::{answers, is_answers, ANSWERS_CAPACITY};
use super::own_names::{requests, stderr, stdin, stdout};

const FOR_PID: &str = include_str!("../../../../src/syscall/microkernel/ipc/reply_inbox.rs");
const INSTALL: &str = include_str!(
    "../../../../src/kernel_core/process_spawn/capsule_spawn/runner/install/install.rs"
);
const DROP: &str = include_str!("../../../../src/ipc/nonos_inbox/drop_pid.rs");
const SHARE: &str = include_str!("../../../../src/syscall/microkernel/ipc/pending_reply/share.rs");

#[test]
fn it_is_no_other_inbox_of_any_pid() {
    for pid in (0..2_000u32).chain([u32::MAX - 1, u32::MAX]) {
        let a = answers(pid);
        assert!([requests(pid), stdin(pid), stdout(pid), stderr(pid)].iter().all(|n| *n != a));
        assert_ne!(a, answers(pid.wrapping_add(1)));
        assert!(!a.starts_with("endpoint."), "no reply endpoint has its name");
    }
}

#[test]
fn a_call_names_it_and_the_spawn_makes_it_before_the_capsule_runs() {
    assert!(FOR_PID.contains(".and_then(|pcb| pcb.reply_inbox())"));
    assert!(FOR_PID.contains(".map(|_| crate::ipc::nonos_inbox::answers_name::answers(pid))"));
    let made = INSTALL.find("own_inboxes::register_answers(pid)?;").expect("made by the spawn");
    assert!(made < INSTALL.find("add_to_run_queue(pid)").unwrap());
    let kept = &DROP[DROP.find("fn unregister_all_but_output").unwrap()..];
    assert!(kept.contains("remove_zeroed(&answers(pid))"), "it goes with its capsule");
}

#[test]
fn one_server_never_fills_it_with_answers_to_calls_that_gave_up() {
    assert!(SHARE.contains("MAX_PER_CALLER: usize = 8;"));
    // One sender holds half the places of an inbox (budget/held.rs).
    const { assert!(ANSWERS_CAPACITY / 2 > 8) };
}

#[test]
fn a_late_answer_does_not_read_as_a_request_left_waiting() {
    const SCAN: &str = include_str!("../../../../src/ipc/nonos_inbox/stuck_scan.rs");
    const TAKE: &str = include_str!("../../../../src/ipc/nonos_inbox/inbox/traffic.rs");
    assert!(is_answers(&answers(17)));
    assert!([requests(17), stdin(17), stdout(17), stderr(17)].iter().all(|n| !is_answers(n)));
    assert!(SCAN.contains("|| is_answers(name)"));
    assert!(TAKE.contains("is_answers(&msg.to)"));
}

/// The two waits that run at once, each taking what is in its inbox and
/// dropping what is not its own (round_trip.rs, recv_reply.rs).
#[derive(Default)]
struct Inboxes(HashMap<String, VecDeque<&'static str>>);

impl Inboxes {
    fn put(&mut self, name: &str, msg: &'static str) {
        self.0.entry(name.into()).or_default().push_back(msg);
    }

    fn wait(&mut self, name: &str, want: &str) -> bool {
        let queue = self.0.entry(name.into()).or_default();
        while let Some(m) = queue.pop_front() {
            if m == want {
                return true;
            }
        }
        false
    }
}

/// Whether the capsule and the kernel each get their answer, whichever of
/// them looks first, when the calls of the capsule are answered in `calls`.
fn both_answered(calls: &str) -> bool {
    let kernels = "endpoint.4294967315";
    [true, false].iter().all(|kernel_first| {
        let mut boxes = Inboxes::default();
        boxes.put(calls, "xhci to usb_msc");
        if *kernel_first {
            boxes.wait(kernels, "usb_msc to the kernel");
        }
        let capsule = boxes.wait(calls, "xhci to usb_msc");
        boxes.put(kernels, "usb_msc to the kernel");
        // The capsule's next call looks in its inbox before the kernel does.
        boxes.wait(calls, "xhci to usb_msc, the next");
        capsule && boxes.wait(kernels, "usb_msc to the kernel")
    })
}

#[test]
fn the_kernel_and_the_capsule_each_get_their_own_answer() {
    assert!(both_answered(&answers(17)));
    assert!(!both_answered("endpoint.4294967315"), "one inbox for both loses an answer");
}
