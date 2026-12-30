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

use nonos_libc::ipc_send_to_pid;

use crate::protocol::notify_send::sent;
use crate::protocol::pending_notices::Notice;
use crate::protocol::{encode_notify, NOTIFY_LEN};
use crate::state::Context;

/// Tell every subscriber, each tried once: a full inbox keeps the notice
/// waiting for that subscriber (resend_pending), and a gone one is dropped.
pub fn broadcast(
    ctx: &mut Context,
    event_kind: u32,
    owner_pid: u32,
    window_id: u32,
    x: u32,
    y: u32,
) {
    let mut frame = [0u8; NOTIFY_LEN];
    encode_notify(&mut frame, event_kind, owner_pid, window_id, x, y);
    let mut stale = [0u32; crate::state::subscriptions::MAX_SUBSCRIBERS];
    let mut stale_count = 0usize;
    let mut to = [0u32; crate::state::subscriptions::MAX_SUBSCRIBERS];
    let mut n = 0usize;
    for pid in ctx.subscriptions.iter() {
        if n < to.len() {
            to[n] = pid;
            n += 1;
        }
    }
    for &pid in to.iter().take(n) {
        let gone = send(ctx, Notice { to: pid, frame });
        if gone && stale_count < stale.len() {
            stale[stale_count] = pid;
            stale_count += 1;
        }
    }
    for pid in stale.iter().take(stale_count) {
        ctx.subscriptions.remove_pid(*pid);
    }
}

/// Send `notice`, tried once; true when its receiver is gone.
pub fn send(ctx: &mut Context, notice: Notice) -> bool {
    let gone = ctx.pending.send(notice, |n| sent(ipc_send_to_pid(n.to, n.frame.as_ref())));
    if gone {
        ctx.pending.forget(notice.to);
    }
    gone
}

/// Offer the waiting notices once more; a subscriber found gone is dropped.
pub fn resend_pending(ctx: &mut Context) {
    let mut gone = [0u32; crate::state::subscriptions::MAX_SUBSCRIBERS];
    let n = ctx.pending.offer_again(|n| sent(ipc_send_to_pid(n.to, n.frame.as_ref())), &mut gone);
    for pid in gone.iter().take(n) {
        ctx.subscriptions.remove_pid(*pid);
    }
}
