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

//! The stack guard, stdout backpressure, and detached threads freed.

use std::process::{Command, Stdio};

use super::run::SELF;

/// A child whose thread recurses past a 64 KiB stack. The overflow must stop
/// at the guard page: either the fault ends the child, or the child goes on
/// and finds its heap canary intact. A corrupted canary, or a recursion that
/// returned, fails.
pub(super) fn stack_guard() -> Result<String, String> {
    use crate::overflow::{CORRUPTED, INTACT, RETURNED, SHALLOW};
    let out = Command::new(SELF)
        .arg("overflow")
        .stdin(Stdio::null())
        .output()
        .map_err(|e| format!("spawn: {e}"))?;
    // Only the verdict the child gives counts. A child ended by a fault proves
    // nothing: an overflow that ran through the heap ends that way too.
    match out.status.code() {
        Some(INTACT) => Ok(
            "the thread ran through its stack and faulted at the guard; the heap canary is intact"
                .into(),
        ),
        Some(CORRUPTED) => Err("the overflow ran past the stack into the heap".into()),
        Some(RETURNED) => Err("an endless recursion returned".into()),
        Some(SHALLOW) => Err("the thread stopped before it had used its stack".into()),
        other => Err(format!("the child exited {other:?}, not with a verdict of its own")),
    }
}

/// A child writes 1 MiB to a piped stdout, four times what the kernel holds
/// for it, while this side reads nothing for three seconds. Every line must
/// arrive, in order: a full pipe makes the writer wait. Lost lines mean the
/// kernel dropped output it had told the child was written.
pub(super) fn stdout_backpressure() -> Result<String, String> {
    use crate::flood::{LINE, LINES};
    use std::io::Read;
    let mut child = Command::new(SELF)
        .arg("flood")
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .spawn()
        .map_err(|e| format!("spawn: {e}"))?;
    std::thread::sleep(std::time::Duration::from_secs(3));
    let mut got = Vec::with_capacity(LINES * LINE);
    child
        .stdout
        .take()
        .ok_or("no stdout pipe")?
        .read_to_end(&mut got)
        .map_err(|e| format!("read: {e}"))?;
    let status = child.wait().map_err(|e| format!("wait: {e}"))?;
    let lines: Vec<&[u8]> = got.split_inclusive(|&b| b == b'\n').collect();
    let first_wrong = (0..LINES).find(|&i| {
        lines
            .get(i)
            .is_none_or(|l| l.len() != LINE || !l.starts_with(format!("{i:06}:").as_bytes()))
    });
    match (status.code(), first_wrong) {
        (Some(0), None) if lines.len() == LINES => Ok(format!("{LINES} lines, {} bytes, in order after a 3 s stall", got.len())),
        (code, Some(i)) => Err(format!("{} of {LINES} lines arrived ({} bytes); line {i} is the first missing or wrong; child exit {code:?}", lines.len(), got.len())),
        (code, None) => Err(format!("{} lines, child exit {code:?}", lines.len())),
    }
}

/// Three thousand detached threads, one after another, each with the 1 MiB
/// stack std gives a thread. Each later spawn frees the stacks of threads
/// that have ended, so the run never holds the 3 GiB that leaked stacks of
/// detached threads would add up to, and no spawn fails for lack of memory.
pub(super) fn detached_threads() -> Result<String, String> {
    const N: usize = 3000;
    let (tx, rx) = std::sync::mpsc::channel::<usize>();
    for i in 0..N {
        let tx = tx.clone();
        std::thread::Builder::new()
            .spawn(move || {
                let _ = tx.send(i);
            })
            .map_err(|e| format!("spawn {i}: {e:?}"))?;
        rx.recv_timeout(std::time::Duration::from_secs(30))
            .map_err(|e| format!("thread {i}: {e:?}"))?;
    }
    Ok(format!("{N} detached threads spawned and ended, their stacks reused"))
}
