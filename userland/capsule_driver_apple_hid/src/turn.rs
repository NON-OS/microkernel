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

//! One turn of the driver: the records waiting, taken in order, then the
//! repeat of the held key.

use nonos_libc::mk_uptime_ms;

use crate::click::settle;
use crate::interfaces::Interfaces;
use crate::read::{read, Read};
use crate::say;

/// Records taken before the held key is looked at again.
const TAKE_MAX: usize = 64;
/// A keyboard reports about every 8 ms.
const POLL_MS: u64 = 4;
/// MTP down, or a read that failed: looked at again this soon.
const RETRY_MS: u64 = 500;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Relay {
    #[default]
    Closed,
    Open,
    Failed,
}

#[derive(Default)]
pub struct Driver {
    pub interfaces: Interfaces,
    relay: Relay,
}

impl Driver {
    /// Returns how long to idle before the next turn, in milliseconds.
    pub fn turn(&mut self, buf: &mut [u8]) -> u64 {
        settle(&mut self.interfaces.posts);
        for _ in 0..TAKE_MAX {
            match read(buf) {
                Read::Record(bytes) => {
                    self.enter(Relay::Open);
                    self.interfaces.take(bytes);
                }
                Read::Empty => {
                    self.enter(Relay::Open);
                    break;
                }
                Read::Closed => {
                    self.enter(Relay::Closed);
                    return RETRY_MS;
                }
                Read::Failed(errno) => {
                    if self.relay != Relay::Failed {
                        say::failed(errno);
                    }
                    self.enter(Relay::Failed);
                    return RETRY_MS;
                }
            }
        }
        self.interfaces.tick(mk_uptime_ms() as u64);
        POLL_MS
    }

    /// Each state is said once, when it is entered; no key stays down over
    /// a relay that cannot be read.
    fn enter(&mut self, now: Relay) {
        if now == self.relay {
            return;
        }
        match now {
            Relay::Open if self.relay == Relay::Closed => say::opened(),
            Relay::Open => {}
            Relay::Closed => {
                say::closed(&self.interfaces.counts, &self.interfaces.posts);
                self.interfaces.close();
            }
            Relay::Failed => self.interfaces.release_all(),
        }
        self.relay = now;
    }
}
