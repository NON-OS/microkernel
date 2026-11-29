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

//! The entries of a list reply, one at a time.

use crate::kind::{Entry, Kind};
use crate::read::{label_ok, WireError};

/// The entries of a checked list reply.
pub struct Entries<'a> {
    pub(crate) rest: &'a [u8],
    pub(crate) left: u16,
}

impl<'a> Iterator for Entries<'a> {
    type Item = Entry<'a>;

    fn next(&mut self) -> Option<Entry<'a>> {
        if self.left == 0 {
            return None;
        }
        // Checked whole by read_list_reply, so this cannot fail.
        let (entry, rest) = entry_at(self.rest).ok()?;
        self.rest = rest;
        self.left -= 1;
        Some(entry)
    }
}

pub(crate) fn entry_at(b: &[u8]) -> Result<(Entry<'_>, &[u8]), WireError> {
    let head = b.get(..3).ok_or(WireError::Short)?;
    let kind = Kind::from_byte(head[0])?;
    let open = match head[1] {
        0 => false,
        1 => true,
        _ => return Err(WireError::Open),
    };
    let len = head[2] as usize;
    let label = b.get(3..3 + len).ok_or(WireError::Short)?;
    if !label_ok(label) {
        return Err(WireError::Label);
    }
    Ok((Entry { kind, open, label }, &b[3 + len..]))
}
