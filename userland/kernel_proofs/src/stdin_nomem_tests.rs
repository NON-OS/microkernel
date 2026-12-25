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

//! A message a call cannot build, once its length is held to the message
//! size, is one the heap could not spare, and every call that hands a
//! capsule's bytes to an inbox answers it ENOMEM, so the caller tries again
//! rather than take it for a bad argument.

/// Each call, and the start of what it answers a message it could not build.
const CALLS: [(&str, &str, &str); 4] = [
    (
        "proc_stdin.rs",
        include_str!("../../../src/syscall/microkernel/proc_stdin.rs"),
        "let Ok(msg) = msg else {",
    ),
    ("ipc/reply.rs", include_str!("../../../src/syscall/microkernel/ipc/reply.rs"), "Err(_) =>"),
    (
        "ipc/reply_to.rs",
        include_str!("../../../src/syscall/microkernel/ipc/reply_to.rs"),
        "Err(_) =>",
    ),
    (
        "ipc/send_to_pid.rs",
        include_str!("../../../src/syscall/microkernel/ipc/send_to_pid.rs"),
        "let Ok(msg) = IpcMessage::new(from.as_str(), dest.as_str(), &data) else {",
    ),
];

/// What `src` answers once its build at `arm` is refused, to the end of
/// that statement.
fn answer<'a>(name: &str, src: &'a str, arm: &str) -> &'a str {
    let built = src.find("IpcMessage::new(").unwrap_or_else(|| panic!("{name} builds no message"));
    let at = built.min(src[..built].rfind("let ").unwrap_or(built));
    let from = at + src[at..].find(arm).unwrap_or_else(|| panic!("{name} has no answer at {arm}"));
    let end = from + src[from..].find(';').expect("the end of the answer");
    &src[from..end]
}

#[test]
fn proc_input_holds_the_length_before_it_builds() {
    let src = CALLS[0].1;
    let build =
        src.find("IpcMessage::new(from.as_str(), name.as_str(), &data)").expect("the build");
    let held =
        src.find("buf_len > crate::ipc::nonos_channel::MAX_MESSAGE_SIZE").expect("the length held");
    assert!(held < build, "the length is held to the message size before the build");
}

#[test]
fn every_call_that_queues_a_capsule_bytes_says_enomem_alike() {
    for (name, src, arm) in CALLS {
        let said = answer(name, src, arm);
        assert!(said.contains("ERRNO_NOMEM"), "{name} answers {said}");
        assert!(!said.contains("ERRNO_INVAL"), "{name} answers {said}");
    }
}
