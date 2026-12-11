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

//! The messages one step of the boot handshake of RTKit sends (rtkit_boot.rs),
//! held without an allocation: the last endpoint-map page reply, every
//! system endpoint started, and AP power ON at most.

use super::rtkit::Message;

/// The most messages one step sends.
pub const OUT_MAX: usize = 7;

/// The messages one step sends, in order.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Out {
    msgs: [Option<Message>; OUT_MAX],
    len: usize,
}

impl Out {
    pub(super) fn push(&mut self, m: Message) {
        self.msgs[self.len] = Some(m);
        self.len += 1;
    }

    pub fn iter(&self) -> impl Iterator<Item = Message> + '_ {
        self.msgs[..self.len].iter().flatten().copied()
    }
}
