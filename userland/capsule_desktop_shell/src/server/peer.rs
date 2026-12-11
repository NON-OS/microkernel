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
//! A peer whose messages steer the shell without a request: the window
//! manager (windows opened, closed, made full screen). Before this check
//! any capsule could post a notice. The input router, the other such peer,
//! is believed through `server::input_source`, whose token every input
//! handler needs.

use core::sync::atomic::{AtomicU32, Ordering};

use nonos_libc::slice::service::service_lookup_into;

use super::peer_rule::from_peer;

pub struct Peer {
    service: &'static [u8],
    pid: AtomicU32,
}

pub static WM: Peer = Peer::new(b"wm");

impl Peer {
    const fn new(service: &'static [u8]) -> Self {
        Self { service, pid: AtomicU32::new(0) }
    }

    /// True when `sender` is the process of this peer.
    pub fn sent(&self, sender: u32) -> bool {
        let known = self.pid.load(Ordering::Relaxed);
        let (ok, pid) = from_peer(sender, known, || registered_pid(self.service));
        self.pid.store(pid, Ordering::Relaxed);
        ok
    }
}

fn registered_pid(name: &[u8]) -> u32 {
    let (mut port, mut pid) = (0u32, 0u32);
    let rc = service_lookup_into(name.as_ref(), Some(&mut port), Some(&mut pid));
    if rc == 0 {
        pid
    } else {
        0
    }
}
