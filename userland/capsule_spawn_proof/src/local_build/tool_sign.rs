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

//! ADR 0006 unit 4b, booted: no tool from spawn_proof, and no trailer for a
//! local build. spawn_proof starts no tool (amendment A4 of the plan), so
//! MkToolRun of tool.cc-test is EPERM to it. Its rooted child asks
//! MkLocalSign on its main thread and on a second thread; the child lacks
//! LocalSign, so the call is refused before the handler, which ends a
//! process for a call outside its declared word with SIGSYS. Either answer,
//! EPERM or that end before it answered, is a refusal; a trailer, any other
//! exit or any other end is not.
//! This does not tell the refusal of a rooted caller from the cap check;
//! the proof crate does (kernel_proofs tool_form_tests.rs).

use std::process::Command;

use super::{MLSG, MTRN, PROGRAM, ROOT};
use crate::raw::{self, call4};

/// The line the child prints for the answer it got.
const ANSWER: &str = "SIGN answer ";

/// The status of a process the cap check ended for a call outside its
/// declared word: 128 and SIGSYS (src/syscall/contract/dispatch.rs).
const ENDED_BY_SIGSYS: i32 = 128 + 31;

/// MkToolRun of a tool, then MkLocalSign from a rooted child on each thread.
pub fn refusals() -> Result<String, String> {
    let name = b"tool.cc-test";
    match call4(MTRN, name.as_ptr() as u64, name.len() as u64, 0, 0) {
        raw::EPERM => {}
        rc => return Err(format!("MkToolRun of tool.cc-test returned {rc}, not EPERM")),
    }
    let main = asked("sign")?;
    let thread = asked("sign-thread")?;
    Ok(format!("MkToolRun of tool.cc-test EPERM; MkLocalSign {main}, on a second thread {thread}"))
}

/// The child started in `mode`, through std Command as a local build rooted
/// at ROOT, and what its MkLocalSign got.
fn asked(mode: &str) -> Result<String, String> {
    let out = Command::new(PROGRAM)
        .arg(mode)
        .current_dir(ROOT)
        .output()
        .map_err(|e| format!("Command refused the local build: {e}"))?;
    let text = String::from_utf8_lossy(&out.stdout);
    let answers: Vec<&str> = text.lines().filter_map(|l| l.strip_prefix(ANSWER)).collect();
    let eperm = raw::EPERM.to_string();
    match answers.as_slice() {
        [] if out.status.code() == Some(ENDED_BY_SIGSYS) => Ok("ended by SIGSYS".into()),
        [rc] if *rc == eperm && out.status.success() => Ok("EPERM".into()),
        other => Err(format!("{mode}: answers {other:?}, {:?}", out.status)),
    }
}

/// The child: one MkLocalSign, on this thread or on a second one, over a
/// few bytes; the line of its answer, exit 0 for EPERM alone.
pub fn sign_child(second_thread: bool) -> i32 {
    let ask = || {
        let elf = [0x7f_u8, b'E', b'L', b'F'];
        raw::trap(MLSG, [elf.as_ptr() as u64, elf.len() as u64, 0, 0, 0, 0])
    };
    let rc = if second_thread {
        match std::thread::spawn(ask).join() {
            Ok(rc) => rc,
            Err(_) => return 2,
        }
    } else {
        ask()
    };
    println!("{ANSWER}{rc}");
    if rc == raw::EPERM {
        0
    } else {
        1
    }
}
