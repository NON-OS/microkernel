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

//! `send` and `receive` through an endpoint capability.

use super::super::types::{Handle, Pid, Table};
use super::meet::{endpoint, push, take_receiver, take_sender};
use super::types::{Delivered, Ipc, IpcError, Msg, Received, Sent, TState, RIGHT_RECV, RIGHT_SEND};

/// The step clock after this step, or ClockExhausted with nothing changed.
pub(super) fn tick(clock: &u64) -> Result<u64, IpcError> {
    clock.checked_add(1).ok_or(IpcError::ClockExhausted)
}

/// `send` (`call` false) or `call` (`call` true) of `msg` through handle `h`.
/// The receiver that blocked first on the endpoint takes it with the
/// capability badge; with none, the caller blocks. A call leaves the
/// caller waiting for the reply of the receiver.
pub fn send(tables: &[Table], ipc: &mut Ipc, clock: &mut u64, caller: Pid, h: Handle, msg: Msg, call: bool) -> Result<Sent, IpcError> {
    let k = endpoint(tables, ipc, caller, h, RIGHT_SEND)?;
    let next = tick(clock)?;
    let c = caller as usize;
    let sent = match take_receiver(ipc, k.object) {
        Some(r) => {
            ipc.inbox[r as usize] = Some(Delivered { from: caller, badge: k.badge, msg });
            ipc.th[r as usize] = TState::Running;
            if call {
                ipc.th[c] = TState::ReplyWait { server: r };
                ipc.reply_to[r as usize] = Some(caller);
            }
            Sent::Delivered { to: r }
        }
        None => {
            ipc.th[c] = TState::SendBlocked { ep: k.object, h, badge: k.badge, msg, call };
            push(ipc, k.object, caller);
            Sent::Blocked
        }
    };
    *clock = next;
    Ok(sent)
}

/// `receive` through handle `h`: take the message of the sender that
/// blocked first on the endpoint, or block, naming `land` as the slot a
/// capability sent with Grant may land in (0 takes none). Refused while
/// the caller owes a reply to a call it took.
pub fn receive(tables: &[Table], ipc: &mut Ipc, clock: &mut u64, caller: Pid, h: Handle, land: Handle) -> Result<Received, IpcError> {
    let k = endpoint(tables, ipc, caller, h, RIGHT_RECV)?;
    let c = caller as usize;
    if ipc.reply_to[c].is_some() {
        return Err(IpcError::OwesReply);
    }
    let next = tick(clock)?;
    let got = match take_sender(ipc, k.object) {
        Some((q, badge, msg, call)) => {
            ipc.inbox[c] = Some(Delivered { from: q, badge, msg });
            if call {
                ipc.th[q as usize] = TState::ReplyWait { server: caller };
                ipc.reply_to[c] = Some(q);
            } else {
                ipc.th[q as usize] = TState::Running;
            }
            Received::Took { from: q }
        }
        None => {
            ipc.th[c] = TState::RecvBlocked { ep: k.object, h, land };
            push(ipc, k.object, caller);
            Received::Blocked
        }
    };
    *clock = next;
    Ok(got)
}
