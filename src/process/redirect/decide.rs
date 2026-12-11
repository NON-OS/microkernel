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

//! What `MkThreadRedirect` decides, as pure functions of the facts the call
//! gathers (adr/0002-thread-redirect.md), so the host proofs hold every
//! refusal in the table of the ADR to its errno.

/// The operations of the call.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Op {
    /// Record the handler of the process; 0 clears it.
    Set,
    /// Mark a thread of the process.
    Redirect,
    /// Return to the registers saved when the caller was redirected.
    Resume,
}

/// Why a call is refused, each with the errno the ADR gives it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refusal {
    /// An operation, address or thread id the call does not take: EINVAL.
    Invalid,
    /// No such thread, or one of another process: ESRCH.
    NoThread,
    /// A Linux guest, whose supervisor stops it instead: EPERM.
    Guest,
    /// A thread whose last redirect is still being handled: EBUSY.
    Busy,
}

pub const fn op(word: u64) -> Option<Op> {
    match word {
        0 => Some(Op::Set),
        1 => Some(Op::Redirect),
        2 => Some(Op::Resume),
        _ => None,
    }
}

/// Op 0: a handler address in the user half, or 0 to clear it.
pub const fn handler(addr: u64, user_max: u64) -> Result<u64, Refusal> {
    if addr <= user_max {
        Ok(addr)
    } else {
        Err(Refusal::Invalid)
    }
}

/// What op 1 knows about its target before it marks it.
#[derive(Clone, Copy, Debug)]
pub struct Target {
    /// The thread process, or None when no thread has this id.
    pub group: Option<u32>,
    pub is_guest: bool,
    /// A context saved by an earlier redirect, not yet resumed.
    pub pending: bool,
}

/// Op 1: thread `tid` of the process of the caller `group`, the caller being
/// `caller`, with the process handler `handler` (0 for none). In the
/// The order of ADR: the width of the id, the thread, the caller itself, a guest, the
/// handler, then a context still being handled.
pub fn redirect(
    tid: u64,
    caller: u32,
    group: u32,
    handler: u64,
    t: Target,
) -> Result<u32, Refusal> {
    let tid = u32::try_from(tid).map_err(|_| Refusal::Invalid)?;
    if t.group != Some(group) {
        return Err(Refusal::NoThread);
    }
    if tid == caller {
        return Err(Refusal::Invalid);
    }
    if t.is_guest {
        return Err(Refusal::Guest);
    }
    if handler == 0 {
        return Err(Refusal::Invalid);
    }
    if t.pending {
        return Err(Refusal::Busy);
    }
    Ok(tid)
}
