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

use nonos_libc::{mk_ipc_recv_from, mk_uptime_ms};

use super::constants::{INPUT_MAGIC, RECV_BLOCK, RECV_RETRY_MS, SERVICE_INBOX};
use super::tick::{wait_ms, wake_due};
use crate::protocol::parse;
use crate::server::respond;
use crate::state::Context;

/// Handle what is in the inbox until it goes quiet or the wake of the loop at
/// uptime `wake_ms` (the next tick, or the expiry of the next toast) is due.
pub(super) fn drain(ctx: &mut Context, rx: &mut [u8], tx: &mut [u8], wake_ms: i64) {
    loop {
        if wake_due(mk_uptime_ms(), wake_ms) {
            return;
        }
        let mut sender_pid = 0u32;
        let most = if crate::server::ready_to_block::ready_to_block(ctx) {
            RECV_BLOCK
        } else {
            RECV_RETRY_MS
        };
        let timeout = wait_ms(mk_uptime_ms(), wake_ms, most);
        let n =
            mk_ipc_recv_from(SERVICE_INBOX, rx.as_mut_ptr(), rx.len(), timeout, &mut sender_pid);
        crate::server::retry_input_subscription::retry_input_subscription(ctx);
        crate::server::retry_wm_subscription::retry_wm_subscription(ctx);
        crate::server::reap_tray::reap_if_due(ctx);
        crate::server::handlers::installed_launch_poll::poll(ctx);
        if n <= 0 || sender_pid == 0 {
            return;
        }
        let msg = &rx[..n as usize];
        // A window notice is believed only from the window manager
        // (`server::peer`), an input frame only from the input router
        // (`server::input_source`); from anyone else either is dropped,
        // never parsed as a request.
        if crate::state::wm_notice::decode_wm_notice(msg).is_some() {
            if crate::server::peer::WM.sent(sender_pid) {
                crate::server::wm_notify::handle(ctx, msg);
            }
            continue;
        }
        if msg.get(..4) == Some(&INPUT_MAGIC[..]) {
            if let Some(by) = crate::server::input_source::routed(sender_pid) {
                crate::server::input::handle(ctx, by, msg);
            }
            continue;
        }
        let (req, body) = match parse(msg) {
            Ok(parsed) => parsed,
            Err((code, req)) => {
                let _ = respond::status(sender_pid, &req, code, tx);
                continue;
            }
        };
        crate::server::dispatch::dispatch(ctx, sender_pid, req, body, tx);
    }
}
