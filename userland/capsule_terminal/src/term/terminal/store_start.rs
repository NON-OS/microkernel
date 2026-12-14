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
//! The Marketplace window asks this Terminal to start an app built and
//! installed here, by name alone (nonos_terminal_start): the store holds no
//! ProcessSpawn, the Terminal does. Only the process that owns the store
//! name is heard; any other frame is dropped unread, as every frame not
//! asked for always was. The name must be an app folder in the home folder
//! with its manifest, program and start tag, and the run is handed to a tab
//! exactly as typed, `nonos dev run NAME` from that folder, so the kernel
//! checks the start tag as it does for a run typed here. The answer says
//! whether the run went to a tab; what the run says shows in that tab.
//! An app imported from another machine is checked and enrolled first
//! (release_start.rs).

use alloc::format;

use nonos_libc::{ipc_send, slice::service::service_lookup_into};
use nonos_terminal_start::{answer, parse_request, parse_start_release, Status};

use super::types::Terminal;
use crate::command::builtin::dev::{imported_home, installed};
use crate::term::cwd::HOME;
use crate::term::handed::Handed;

const STORE: &[u8] = b"app.store";

/// The store service port, when `sender` is the process that owns it now.
fn store_port(sender: u32) -> Option<u32> {
    let (mut port, mut pid) = (0u32, 0u32);
    let rc = service_lookup_into(STORE, Some(&mut port), Some(&mut pid));
    (rc >= 0 && pid != 0 && port != 0 && pid == sender).then_some(port)
}

impl Terminal {
    /// True when a tab changed.
    pub(super) fn store_frame(&mut self, sender: u32, frame: &[u8]) -> bool {
        let Some(port) = store_port(sender) else { return false };
        if let Some((seq, name)) = parse_start_release(frame) {
            return self.store_release(port, seq, name);
        }
        let Some((seq, name)) = parse_request(frame) else {
            let seq = frame.get(..4).map_or(0, |b| u32::from_le_bytes([b[0], b[1], b[2], b[3]]));
            let _ = ipc_send(port as u64, &answer(seq, Status::Invalid));
            return false;
        };
        let name = core::str::from_utf8(name).unwrap_or("");
        let (status, changed) = if installed(self.cur(), name) {
            self.hand_run(name)
        } else if imported_home(self.cur(), name) {
            self.store_enrol(port, seq, name);
            return false;
        } else {
            (Status::NotInstalled, false)
        };
        let _ = ipc_send(port as u64, &answer(seq, status));
        changed
    }

    /// `nonos dev run NAME` from the home folder handed to a tab, exactly
    /// as typed: the status for the store, and whether a tab changed.
    pub(super) fn hand_run(&mut self, name: &str) -> (Status, bool) {
        let home = core::str::from_utf8(HOME).unwrap_or("/");
        let line = format!("cd {home} && nonos dev run {name}");
        match self.place_handed(Handed::Run(line.as_bytes())) {
            true => (Status::Started, true),
            false => (Status::Busy, true),
        }
    }
}
