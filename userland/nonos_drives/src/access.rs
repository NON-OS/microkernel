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

//! What may be done to a stick, decided once when it is looked at.

use nonos_foreign_fs::check::{Damage, Health};
use nonos_foreign_fs::look::{Format, Look, Volume};
use nonos_foreign_fs::FsError;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Access {
    /// Its files are listed and read, and written.
    ReadWrite,
    /// Its files are listed and read, never written.
    ReadOnly(ReadOnly),
    /// Nothing on it is read as files, and nothing is written.
    Closed(Closed),
}

/// Why a readable stick is not written.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ReadOnly {
    /// The kernel grants this service no writes to a stick.
    NoWriteRight,
    /// A format read here but not written (NTFS).
    Format(Format),
    /// A read through it found damage a write would make worse.
    Damaged(Damage),
}

/// Why a stick is not opened.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Closed {
    /// No format read here.
    Unknown,
    /// A format matched but its volume does not read.
    Unreadable(FsError),
}

/// What may be done to a stick that `look` found as `seen`, `may_write`
/// when the kernel grants this service writes.
pub fn access(seen: &Look, may_write: bool) -> Access {
    match seen {
        Look::Unknown => Access::Closed(Closed::Unknown),
        Look::Unreadable(e) => Access::Closed(Closed::Unreadable(*e)),
        Look::Volume(Volume { health: Health::Damaged(d), .. }) => {
            Access::ReadOnly(ReadOnly::Damaged(*d))
        }
        Look::Volume(v) if !v.format.writes() => Access::ReadOnly(ReadOnly::Format(v.format)),
        Look::Volume(_) if !may_write => Access::ReadOnly(ReadOnly::NoWriteRight),
        Look::Volume(_) => Access::ReadWrite,
    }
}
