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

//! `reply`: the one-shot answer to a call a server took.

use super::super::types::Pid;
use super::rule::tick;
use super::types::{Delivered, Ipc, IpcError, Msg, TState};

/// Answer the call `caller` took with `msg`. The caller waiting on it runs
/// again with the reply (badge 0), and the right is spent. Refused if the
/// caller took no call.
pub fn reply(ipc: &mut Ipc, clock: &mut u64, caller: Pid, msg: Msg) -> Result<Pid, IpcError> {
    if !ipc.running(caller) {
        return Err(IpcError::NotRunning);
    }
    let q = match ipc.reply_to[caller as usize] {
        Some(q) => q,
        None => return Err(IpcError::NoRight),
    };
    let next = tick(clock)?;
    ipc.inbox[q as usize] = Some(Delivered { from: caller, badge: 0, msg });
    ipc.th[q as usize] = TState::Running;
    ipc.reply_to[caller as usize] = None;
    *clock = next;
    Ok(q)
}
