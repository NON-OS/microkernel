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

//! An interface of the Apple keyboard: the shared reader, and around it what
//! holds for this keyboard alone: whether a key was
//! typed. Another driver mounts the reader and gets none of it.

use crate::interface::{Fed, Interface};
use crate::typing::types;

pub struct Keyboard {
    read: Interface,
    /// The keys down, for `types`.
    down: [u8; 6],
    /// A key that types went down in the last report fed.
    pub typed: bool,
}

impl Keyboard {
    pub fn new(descriptor: &[u8]) -> Option<Self> {
        let read = Interface::new(descriptor)?;
        Some(Self { read, down: [0; 6], typed: false })
    }

    pub fn feed(&mut self, raw: &[u8]) -> Fed {
        self.typed = false;
        // One of media keys alone has no key to type.
        if self.read.layout.keys.is_none() {
            return self.read.feed(raw);
        }
        let Self { read, down, typed } = self;
        read.feed_as(raw, |_, _, report| {
            *typed = types(down, &report);
            Some(report)
        })
    }

    pub fn tick(&mut self, now_ms: u64) {
        self.read.tick(now_ms);
    }

    pub fn release_all(&mut self) {
        self.read.release_all();
    }
}
