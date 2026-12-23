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

//! Reading a file a window at a time into room already made for it, for
//! the bytes of an executable mapping (map_exec_held.rs). Only bytes in
//! hand: a read that comes back longer or shorter than it asked for means
//! the file is not the length it had, and nothing is kept of it.

use alloc::vec::Vec;

/// Fill `into` from `read(offset, len)`, at most `window` bytes a read.
pub fn fill_windows(
    into: &mut [u8],
    window: u32,
    mut read: impl FnMut(u64, u32) -> Result<Vec<u8>, &'static str>,
) -> Result<(), &'static str> {
    let window = (window as usize).max(1);
    let mut done = 0usize;
    while done < into.len() {
        let want = (into.len() - done).min(window);
        let got = read(done as u64, want as u32)?;
        if got.len() != want {
            return Err("the file read back another length than it had");
        }
        into[done..done + want].copy_from_slice(&got);
        done += want;
    }
    Ok(())
}
