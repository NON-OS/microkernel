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

//! Eject: every write stops, the stick puts down what its own cache holds,
//! and only then is it safe to remove. A stick never written this boot has
//! nothing held, so it is safe at once.

use crate::access::Access;
use crate::stick::Stick;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EjectState {
    /// In use: read, and written if `Access` allows.
    Mounted,
    /// Written to the medium; nothing more is read or written.
    Safe,
    /// The flush failed: writes stay stopped, and Eject may be chosen again.
    Failed,
}

/// Eject a stick of `access`, `wrote` when anything was written to it.
pub fn eject<S: Stick>(access: Access, wrote: bool, stick: &mut S) -> EjectState {
    if access != Access::ReadWrite || !wrote {
        return EjectState::Safe;
    }
    match stick.flush() {
        Ok(()) => EjectState::Safe,
        Err(_) => EjectState::Failed,
    }
}
