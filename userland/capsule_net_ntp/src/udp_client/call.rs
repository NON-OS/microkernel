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

//! One call to net.udp, held to `CALL_WAIT_MS`. With no bound, one answer
//! net.udp lost or never sent held the capsule for good: no sync then or
//! later. A call with no answer in time fails as any other that net.udp
//! could not take, and says so on one line naming the op; the same op
//! missing in a row says it once, until an answer comes.

use core::sync::atomic::{AtomicU16, Ordering};

use alloc::format;

use nonos_libc::ipc_call;
use nonos_libc::slice::bytes::debug_line;

use super::header::{OP_BIND, OP_RECV, OP_SEND};

/// How long a call to net.udp waits for its answer: well inside the
/// exchange of a sync (sync.rs), as net.udp answers each op at once, a
/// receive with nothing queued included.
pub const CALL_WAIT_MS: u64 = 1_000;

const E_TIMEDOUT: i64 = -110;

/// The op whose last call had no answer, 0 once one is answered.
static MISSED: AtomicU16 = AtomicU16::new(0);

/// Why a call came back with nothing.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Unanswered {
    /// No answer within `CALL_WAIT_MS`.
    InTime,
    /// The call itself failed.
    Failed,
}

/// Call net.udp at `udp_port` with `req`, an `op` request, the answer into
/// `resp`: the number of bytes that came back.
pub fn call(udp_port: u32, op: u16, req: &[u8], resp: &mut [u8]) -> Result<usize, Unanswered> {
    let rc = ipc_call(udp_port as u64, req, resp, CALL_WAIT_MS);
    if rc == E_TIMEDOUT {
        if MISSED.swap(op, Ordering::Relaxed) != op {
            say_missed(op);
        }
        return Err(Unanswered::InTime);
    }
    MISSED.store(0, Ordering::Relaxed);
    if rc < 0 {
        return Err(Unanswered::Failed);
    }
    Ok(rc as usize)
}

fn say_missed(op: u16) {
    let line = format!("[NTP] net.udp {} had no answer in {} ms\n", op_word(op), CALL_WAIT_MS);
    let _ = debug_line(line.as_bytes());
}

fn op_word(op: u16) -> &'static str {
    match op {
        OP_BIND => "bind",
        OP_SEND => "send",
        OP_RECV => "recv",
        _ => "a call",
    }
}
