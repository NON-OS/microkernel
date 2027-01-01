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
//! holds for this keyboard alone: what Fn makes of a key, and whether a key was
//! typed. Another driver mounts the reader and gets none of it.

use crate::hid::report::read::value;
use crate::interface::{Fed, Interface};
use crate::layer::Layer;
use crate::typing::types;

pub struct Keyboard {
    read: Interface,
    layer: Layer,
    /// The keys down, for `types`.
    down: [u8; 6],
    /// A key that types went down in the last report fed.
    pub typed: bool,
}

impl Keyboard {
    pub fn new(descriptor: &[u8]) -> Option<Self> {
        let read = Interface::new(descriptor)?;
        Some(Self { read, layer: Layer::default(), down: [0; 6], typed: false })
    }

    pub fn feed(&mut self, raw: &[u8]) -> Fed {
        self.typed = false;
        // One of media keys alone has no key to type.
        if self.read.layout.keys.is_none() {
            return self.read.feed(raw);
        }
        let Self { read, layer, down, typed } = self;
        read.feed_as(raw, |keys, body, mut report| {
            // Any value but 0 is Fn held, as hid-apple.c of Linux reads the
            // usage (AsahiLinux/linux at 8488d50bbc52, `fn_on = !!value`);
            // an M5 gives it seven bits. Without an Fn key nothing could reach the keys behind it.
            if let Some(f) = keys.function {
                report = layer.apply(report, value(body, f.at, f.size, 0)? != 0);
            }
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
