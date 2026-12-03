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

//! The session `run_tty` starts, as the fixture user, and the terminal's
//! size, sent at login and again when it changes.

use super::client::Loop;
use super::{urandom, Clock};
use crate::kit::host::HOST_NAME;
use crate::kit::roles_build::grant::GrantB;
use crate::kit::roles_build::keys::K;
use crate::kit::user::{attester, policy, User};
use nsh_client::connect::term::{size, Raw};
use nsh_client::{Client, Config};
use nsh_crypto::Secret;
use std::time::{Duration, Instant};

/// The fixture user's client, with the fixture grant, before its handshake.
pub fn start(clock: &Clock) -> Option<Loop> {
    let cfg = Config {
        host: HOST_NAME.to_vec(),
        now_ms: clock.now(),
        policy: policy(),
        grant: GrantB::default().bytes(),
    };
    let (mut seed, mut random) = ([0u8; 32], [0u8; 32]);
    if !(urandom(&mut seed) && urandom(&mut random)) {
        return None;
    }
    Client::new(cfg, attester(), User(K::User), Secret::take(&mut seed), random).ok()
}

/// The terminal's size as last sent, and when it was last asked.
pub struct Sized {
    sent: Option<(u16, u16)>,
    asked: Instant,
}

impl Default for Sized {
    fn default() -> Self {
        Sized { sent: None, asked: Instant::now() }
    }
}

impl Sized {
    /// Send the size at first, then whenever it changed, asking at most four
    /// times a second.
    pub fn follow(&mut self, c: &mut Loop, raw: &Raw) {
        let due = self.sent.is_none() || self.asked.elapsed() >= Duration::from_millis(250);
        if !(raw.is_raw() && due) {
            return;
        }
        self.asked = Instant::now();
        if let Some(now) = size().filter(|n| Some(*n) != self.sent) {
            let _ = c.window(now.0, now.1);
            self.sent = Some(now);
        }
    }
}
