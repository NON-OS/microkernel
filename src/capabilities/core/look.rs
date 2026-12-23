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

//! What a process holds at a handle, for `identify` (KIDN): refused as
//! every other call refuses the same thing, so a program sees one answer
//! for one cause. No table of the process: NoCaller; handle 0 or past the
//! end of its table: BadHandle; an empty slot: Empty.

use super::life::Held;
use super::types::{CapError, Handle, Pid};

/// The kind, rights and badge of the capability `caller`, of the process
/// `key`, holds at `h`.
pub fn identify(h: &Held, caller: Pid, key: usize, at: Handle) -> Result<(u8, u16, u64), CapError> {
    if !h.owned(caller, key) {
        return Err(CapError::NoCaller);
    }
    let slots = &h.tables[caller as usize].slots;
    if at == 0 || at as usize >= slots.len() {
        return Err(CapError::BadHandle);
    }
    let k = slots[at as usize].ok_or(CapError::Empty)?;
    Ok((k.kind, k.rights, k.badge))
}
