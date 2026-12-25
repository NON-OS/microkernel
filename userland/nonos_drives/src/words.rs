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
/// A device on the stick's port that is not a stick: of another class, or
/// with a configuration whose lengths do not add up.
pub const OTHER_DEVICE: &str = "This device isn't supported";
/// The stage the stick driver reports for such a device, the first byte of
/// its report (capsule_driver_usb_msc scan/stage.rs, `NotStorage`).
pub const STAGE_NOT_STORAGE: u8 = 6;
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
        Access::ReadOnly(ReadOnly::Damaged(d)) => Some(format!(
            "This drive is damaged: {}. It opens read-only, so nothing on it is changed; \
             repair it on another computer",
            d.words()
        )),
        Access::Closed(Closed::Unknown) => Some(UNKNOWN.into()),
        Access::Closed(Closed::Unreadable(e)) => {
            Some(format!("This drive can't be read ({e}), so nothing on it is changed"))
        }
    }
}

/// The words for the stick driver's last stage, or None for a stage the
/// card says nothing of its own for.
pub fn stage_note(stage: u8) -> Option<&'static str> {
    (stage == STAGE_NOT_STORAGE).then_some(OTHER_DEVICE)
}
