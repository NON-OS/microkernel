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

use crate::protocol::{Request, E_INVAL, NOTIFY_BODY_MAX, NOTIFY_REQ_LEN};
use crate::server::respond;
use crate::state::{Context, NotifyLevel};

pub fn handle(ctx: &mut Context, sender_pid: u32, req: &Request, body: &[u8], tx: &mut [u8]) {
    if body.len() != NOTIFY_REQ_LEN {
        let _ = respond::status(sender_pid, req, E_INVAL, tx);
        return;
    }
    let Some(level_raw) = super::u32_at(body, 0) else {
        let _ = respond::status(sender_pid, req, E_INVAL, tx);
        return;
    };
    let Some(body_len) = super::u32_at(body, 4) else {
        let _ = respond::status(sender_pid, req, E_INVAL, tx);
        return;
    };
    let Some(level) = NotifyLevel::from_u32(level_raw) else {
        let _ = respond::status(sender_pid, req, E_INVAL, tx);
        return;
    };
    if (body_len as usize) > NOTIFY_BODY_MAX {
        let _ = respond::status(sender_pid, req, E_INVAL, tx);
        return;
    }
    if !crate::state::indicators::notify_gate::shows(level) {
        // Accepted and dropped: the sender learns nothing about the setting.
        let _ = respond::status(sender_pid, req, 0, tx);
        return;
    }
    let text_end = (8 + body_len as usize).min(body.len());
    let text = super::notify_from::attributed(sender_pid, &body[8..text_end]);
    // Put up, not painted: the loop brings the panel in line with the queue
    // once the inbox is drained (runner/run.rs), within a frame, so a burst
    // of notices costs one frame, not a whole chrome painted for each.
    ctx.toasts.push(&text, level, crate::server::toast_clock::now());
    let _ = respond::status(sender_pid, req, 0, tx);
}
