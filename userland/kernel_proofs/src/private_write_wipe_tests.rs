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

//! MkPrivateWrite stages the bytes of the caller on the kernel stack and
//! wipes them there once the call is answered, whichever way: taken,
//! refused by a full inbox or a heap too low to hold the message, or a copy
//! that faulted part way (private_write.rs).

use crate::proofs::proofs_4::ipc_wipe::message::IpcMessage;
use crate::proofs::proofs_4::ipc_wipe::watch::with_heap_left;

const SRC: &str = include_str!("../../../src/syscall/microkernel/private_write.rs");
const ZERO: &str = include_str!("../../../src/crypto/util/misc.rs");

fn body(name: &str) -> &'static str {
    let at = SRC.find(&format!("fn {name}(")).unwrap_or_else(|| panic!("no fn {name}"));
    let end = at + SRC[at..].find("\n}\n").expect("its end");
    &SRC[at..end]
}

#[test]
fn the_stage_is_wiped_after_every_answer() {
    let call = body("sys_private_write");
    let staged = call.find("let mut buf = [0u8; MAX_LEN];").expect("the stage");
    // Before the stage only the arguments are refused; after it nothing
    // returns but through the wipe.
    assert!(!call[staged..].contains("return "), "a return skips the wipe: {call}");
    let sent = call.find("let rc = send(&mut buf[..len as usize], user_ptr);").expect("the send");
    let wiped = call.find("crate::crypto::secure_zero(&mut buf);").expect("the wipe");
    assert!(staged < sent && sent < wiped);
    assert!(call.trim_end().ends_with("rc"), "the answer is given after the wipe");
}

#[test]
fn every_answer_of_the_send_comes_back_to_the_wipe() {
    let send = body("send");
    assert!(!send.contains("buf.fill(0)"), "the wipe is the caller's, on every path");
    for answer in ["return ERRNO_FAULT;", "return ERRNO_NODEV;", "return ERRNO_BUSY;"] {
        assert!(send.contains(answer), "{answer}");
    }
    // A copy that faults part way leaves part of the bytes in buf: it is
    // answered from inside the send, so the wipe still follows.
    let fault = send.find("return ERRNO_FAULT;").expect("the fault");
    assert!(send[..fault].contains("copy_from_user(user_ptr, buf)"));
}

#[test]
fn the_wipe_is_a_volatile_store_of_every_byte() {
    let zero = &ZERO[ZERO.find("pub fn secure_zero(").expect("secure_zero")..];
    let zero = &zero[..zero.find("\n}\n").expect("its end")];
    assert!(zero.contains("for byte in buffer.iter_mut()"));
    assert!(zero.contains("core::ptr::write_volatile(byte, 0)"));
    assert!(zero.contains("compiler_fence"));
}

// At low memory the message cannot be built; the call is answered EBUSY,
// takes nothing, and the stage is wiped like any other answer.
#[test]
fn at_low_memory_the_write_is_refused_and_takes_nothing() {
    let bytes = [0x5au8; 256];
    for left in [0, 8, 32, 200] {
        let built =
            with_heap_left(left, || IpcMessage::new("stdout.9", "stdout.9", &bytes).is_ok());
        assert!(!built, "built with {left} bytes left");
    }
    let send = body("send");
    let build = &send[send.find("IpcMessage::new(&name, &name, buf) else {").expect("the build")..];
    assert!(build[..build.find("};").expect("its end")].contains("return ERRNO_BUSY;"));
}
