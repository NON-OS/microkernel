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

//! What Files says of the stick: its name, its size and format, and a line
//! when it is not opened, not written, or ejected.

use alloc::format;
use alloc::string::String;

use crate::access::{Access, Closed, ReadOnly};
use crate::eject::EjectState;
use crate::size::size_text;
use crate::stick::SECTOR_BYTES;
use crate::watch::{Drive, Shown};

/// The name a stick with no label is shown by.
pub const NO_LABEL: &str = "USB drive";

pub const NOT_OPENABLE: &str = "USB drives can't be opened on this build yet";
pub const UNKNOWN: &str = "NONOS can't read this drive's format, so nothing on it is changed";
pub const NO_WRITES: &str =
    "Writing to USB drives isn't available yet, so this drive opens read-only";

/// The stick's name: its label, or "USB drive".
pub fn title(d: &Drive) -> &str {
    d.label.as_deref().unwrap_or(NO_LABEL)
}

/// Its size, and its format when one is read: "16 GB · FAT32".
pub fn detail(d: &Drive) -> String {
    let size = size_text(d.stat.sectors.saturating_mul(SECTOR_BYTES));
    match d.format {
        Some(f) => format!("{size} · {}", f.name()),
        None => size,
    }
}

/// The line under it, or None for a stick in use with nothing to say.
pub fn note(shown: &Shown) -> Option<String> {
    let d = match shown {
        Shown::Empty => return None,
        Shown::NotOpenable => return Some(NOT_OPENABLE.into()),
        Shown::Drive(d) => d,
    };
    match d.eject {
        EjectState::Safe => return Some(format!("Safe to remove {}", title(d))),
        EjectState::Failed => {
            return Some(format!(
                "{} could not finish writing. Keep it plugged in and choose Eject again",
                title(d)
            ))
        }
        EjectState::Mounted => {}
    }
    match d.access {
        Access::ReadWrite => None,
        Access::ReadOnly(ReadOnly::NoWriteRight) => Some(NO_WRITES.into()),
        Access::ReadOnly(ReadOnly::Format(f)) => {
            Some(format!("{} drives open read-only", f.name()))
        }
        Access::Closed(Closed::Unknown) => Some(UNKNOWN.into()),
        Access::Closed(Closed::Unreadable(e)) => {
            Some(format!("This drive can't be read ({e}), so nothing on it is changed"))
        }
    }
}
