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

//! Moving frames: the model's commands out to the transport, and what the
//! transport has in to the model.

use nonos_libc::mk_uptime_ms;
use nonos_libc::slice::bytes::debug_line;

use super::app::SimplexUi;
use crate::model::box_ask::BoxAsk;
use crate::model::focus::Conn;
use crate::model::pick_ask::PickAsk;
use crate::proto::envelope::incoming;
use crate::proto::frame::frame;

/// The most frames one pump reads, so a flood cannot hold the window.
const MAX_FRAMES: usize = 64;
/// The most rounds of box and Files calls one pump makes: a file moves this
/// many chunks a tick, and the window still answers between them.
const MAX_ROUNDS: usize = 8;

impl SimplexUi {
    /// The outbox to the core while the channel is up; a command the channel
    /// went down on waits, with every one after it.
    fn flush(&mut self) {
        if !self.link.up() {
            return;
        }
        let (link, corr) = (&mut self.link, &mut self.corr);
        self.model.flush(|cmd| {
            *corr = corr.wrapping_add(1);
            link.send(&frame(*corr, &cmd.text()));
            link.up()
        });
    }

    /// One round of the calls waiting on the box and on Files. A box call
    /// with no answer waits for the next pump, but one a file was moving by
    /// stops that file; a pick that opens hands the keys to Files.
    fn calls(&mut self) -> bool {
        let mut changed = false;
        for ask in core::mem::take(&mut self.model.box_out) {
            match crate::serve::boxcall::box_call(&ask) {
                Some(a) => self.model.box_answered(&ask, &a),
                None if matches!(ask, BoxAsk::Put { .. } | BoxAsk::Get { .. }) => {
                    self.model.box_failed(&ask)
                }
                None => {
                    self.model.box_out.push(ask);
                    continue;
                }
            }
            changed = true;
        }
        for ask in core::mem::take(&mut self.model.pick_out) {
            let a = crate::serve::pickcall::pick_call(&ask);
            if let (PickAsk::Open(_) | PickAsk::Save(..), Some(a)) = (&ask, &a) {
                if a.status == nonos_pick_wire::P_OK {
                    let _ = nonos_app_skeleton::clients::wm::focus_hand(a.pid);
                }
            }
            self.model.pick_answered(&ask, a.as_ref());
            changed = true;
        }
        changed
    }

    /// Sends what waits and reads what came; true when the window must
    /// repaint.
    pub fn pump(&mut self) -> bool {
        let mut changed = false;
        if self.link.up() && self.model.conn == Conn::Offline {
            self.model.conn = Conn::Waiting;
            changed = true;
        }
        if !self.link.up() && self.model.conn != Conn::Offline {
            self.model.lost();
            changed = true;
        }
        for _ in 0..MAX_FRAMES {
            self.flush();
            let Some(text) = self.link.recv() else { break };
            if let Some(msg) = incoming(&text) {
                changed |= self.model.apply(msg);
            }
        }
        self.flush();
        self.model.transfer_tick(u64::try_from(mk_uptime_ms()).unwrap_or(0));
        for _ in 0..MAX_ROUNDS {
            if self.model.box_out.is_empty() && self.model.pick_out.is_empty() {
                break;
            }
            changed |= self.calls();
        }
        if self.model.take_notice(mk_uptime_ms()) {
            super::notify::notify_shell();
        }
        for line in self.model.serial.drain(..) {
            let _ = debug_line(alloc::format!("{line}\n").as_bytes());
        }
        changed
    }
}
