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

//! OP_LAUNCH_LIST: the apps, then the tools, then the installed apps, in the
//! order the Launchpad shows them, each with whether a window of it is open.

use alloc::vec;

use nonos_launch_proto::{read_list_request, write_unchanged, LIST_REPLY_MAX};

use super::entries::write_entries;
use super::sender::from_terminal_window;
use crate::protocol::{Request, E_INVAL, E_PERM, HDR_LEN, STATUS_LEN};
use crate::server::respond;
use crate::state::Context;

/// The generation's place in a written list; the entries follow it.
const GENERATION_LEN: usize = 4;

pub fn handle(ctx: &mut Context, sender_pid: u32, req: &Request, body: &[u8], tx: &mut [u8]) {
    if !from_terminal_window(ctx, sender_pid) {
        let _ = respond::status(sender_pid, req, E_PERM, tx);
        return;
    }
    let Ok(held) = read_list_request(body) else {
        let _ = respond::status(sender_pid, req, E_INVAL, tx);
        return;
    };
    let mut reply = vec![0u8; LIST_REPLY_MAX];
    // Written with a stand-in generation, then given the one the entries earn.
    let Ok(n) = write_entries(ctx, &mut reply) else {
        let _ = respond::status(sender_pid, req, E_INVAL, tx);
        return;
    };
    let generation = ctx.store_apps.launch_list.settle(&reply[GENERATION_LEN..n]);
    let n = if held == Some(generation) {
        write_unchanged(&mut reply, generation).unwrap_or(0)
    } else {
        reply[..GENERATION_LEN].copy_from_slice(&generation.to_le_bytes());
        n
    };
    // The list is longer than the frame loop's buffer, so it goes out in a
    // frame of its own size.
    let mut frame = vec![0u8; HDR_LEN + STATUS_LEN + n];
    let _ = respond::payload(sender_pid, req, &reply[..n], &mut frame);
}
