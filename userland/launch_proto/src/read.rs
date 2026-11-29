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

//! Why a message was refused, and the reading of its fields.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WireError {
    /// Fewer bytes than a field needs.
    Short,
    /// Bytes left after the last field.
    Trailing,
    /// A generation of 0, which no list has.
    Generation,
    /// A count past `ENTRIES_MAX`, or `UNCHANGED` where it may not be.
    Count,
    /// A kind other than app, tool or installed.
    Kind,
    /// An open flag other than 0 or 1.
    Open,
    /// A label empty, past `LABEL_MAX`, or holding a control byte.
    Label,
    /// A status other than opened, raised, awaiting consent or refused.
    Status,
    /// Words empty, or holding a control byte.
    Words,
    /// The buffer written into cannot hold the message.
    Room,
}

pub(crate) fn u16_at(b: &[u8], at: usize) -> Result<u16, WireError> {
    let s = b.get(at..at + 2).ok_or(WireError::Short)?;
    Ok(u16::from_le_bytes([s[0], s[1]]))
}

pub(crate) fn u32_at(b: &[u8], at: usize) -> Result<u32, WireError> {
    let s = b.get(at..at + 4).ok_or(WireError::Short)?;
    Ok(u32::from_le_bytes([s[0], s[1], s[2], s[3]]))
}

/// Printable text: no control byte. UTF-8 is the asker's to show.
pub(crate) fn printable(b: &[u8]) -> bool {
    b.iter().all(|&c| c >= 0x20 && c != 0x7F)
}

pub(crate) fn label_ok(label: &[u8]) -> bool {
    !label.is_empty() && label.len() <= crate::LABEL_MAX && printable(label)
}
