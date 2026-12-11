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

//! Asking the Terminal to start an app built here: one frame to its
//! service, sent without waiting. The answer comes back to the store
//! service and reaches the window through peer_frame.

use nonos_libc::{ipc_send, slice::service::service_lookup_into};
use nonos_terminal_start::{request, Status};

use super::asked::Asked;
use super::local_start::{heard, local, Local, Pending};
use super::market::next_id;
use super::state::State;

const TERMINAL: &[u8] = b"app.terminal";

impl State {
    /// What Enter does for the selected listing when it is an app built
    /// here, or None when Enter does what it always did.
    pub fn enter_local(&mut self) -> Option<Asked> {
        match local(self.current()?) {
            Local::Start(name) => {
                let name = name.to_vec();
                Some(self.start_local(&name))
            }
            Local::NotReady => Some(Asked::NotReady),
            Local::Other => self.ask_trust(),
        }
    }

    fn start_local(&mut self, name: &[u8]) -> Asked {
        self.starting = None;
        let (mut port, mut pid) = (0u32, 0u32);
        let rc = service_lookup_into(TERMINAL, Some(&mut port), Some(&mut pid));
        if rc < 0 || pid == 0 || port == 0 {
            return Asked::NoTerminal;
        }
        let seq = next_id();
        let Some(frame) = request(seq, name) else {
            return Asked::Terminal(Status::Invalid as i32);
        };
        if ipc_send(port as u64, &frame) < 0 {
            return Asked::NoTerminal;
        }
        let sent_ms = super::fill_step::now_ms();
        self.starting = Some(Pending { seq, terminal: pid, sent_ms });
        Asked::Starting
    }

    /// A frame from another process: the Terminal answer to the request
    /// awaited, or dropped unread. True when the status line changed.
    pub fn heard_start(&mut self, sender: u32, frame: &[u8]) -> bool {
        let Some(status) = heard(self.starting, sender, frame) else { return false };
        self.starting = None;
        self.asked = Some(Asked::Terminal(status));
        true
    }
}
