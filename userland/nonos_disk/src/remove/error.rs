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

//! Why a removal stopped, each variant a fact the caller can show.

use core::fmt;

use crate::sink::SinkError;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RemoveError {
    /// The disk would not say its size or give back its first sectors.
    Unread,
    /// The primary table is not the one the installer writes: another
    /// system, a shared disk, a blank disk or a damaged table. Nothing was
    /// written.
    NotNonos,
    /// The device refused a write or the flush.
    Sink(SinkError),
}

impl From<SinkError> for RemoveError {
    fn from(e: SinkError) -> Self {
        RemoveError::Sink(e)
    }
}

impl fmt::Display for RemoveError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            RemoveError::Unread => f.write_str("the disk did not answer a read"),
            RemoveError::NotNonos => {
                f.write_str("this disk does not hold NONOS alone, so nothing was removed")
            }
            RemoveError::Sink(e) => write!(f, "the disk refused a write ({})", e.0),
        }
    }
}
