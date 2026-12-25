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

//! Which outputs show a picture on a safe mode, as each STATE says
//! (SAFE_MODE: the monitor's EDID did not read, and SCANNING_OUT), kept as
//! one bit an output for the shell to tell the person (OUTPUT_SAFE). And
//! when output 0 is lost and dark, so its size is followed though the poll
//! repaints: the size it had cannot be put back, and the one its driver
//! names may; on a safe mode, a size asked for before may be asked again.
//! Pure.

use nonos_gfx_wire::body::state::{LOST, SAFE_MODE, SCANNING_OUT};
use nonos_gfx_wire::State;

/// `mask` with output `o`'s bit as its STATE says; no answer leaves it.
pub fn mark(mask: u32, o: u16, state: Option<&State>) -> u32 {
    let (Some(s), Some(bit)) = (state, 1u32.checked_shl(u32::from(o))) else { return mask };
    match s.flags & (SAFE_MODE | SCANNING_OUT) == SAFE_MODE | SCANNING_OUT {
        true => mask | bit,
        false => mask & !bit,
    }
}

/// Whether output 0 says lost and nothing shows on it.
pub fn dark(state: Option<&State>) -> bool {
    state.is_some_and(|s| s.flags & LOST != 0 && s.flags & SCANNING_OUT == 0)
}

/// Whether output 0 is dark on a safe mode, waiting for its size.
pub fn dark_safe(state: Option<&State>) -> bool {
    dark(state) && state.is_some_and(|s| s.flags & SAFE_MODE != 0)
}
