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

//! The desktop clipboard as the clipboard service keeps it: one entry, a
//! generation that counts every change, and whether this process made the
//! entry. clear_if clears only this process's entry at the generation given,
//! so nothing copied since is lost.

use super::with;

/// Set the entry from another app, as the host's `clip-set` does.
pub fn set_from_elsewhere(text: Vec<u8>) {
    with(|d| {
        d.clipboard = text;
        d.clipboard_generation += 1;
        d.clipboard_mine = false;
    });
}

pub fn clipboard_copy(text: &[u8]) -> Result<(), &'static str> {
    with(|d| {
        d.clipboard = text.to_vec();
        d.clipboard_generation += 1;
        d.clipboard_mine = true;
    });
    Ok(())
}

pub fn clipboard_paste(out: &mut [u8]) -> Result<usize, &'static str> {
    with(|d| {
        let n = d.clipboard.len().min(out.len());
        out[..n].copy_from_slice(&d.clipboard[..n]);
        Ok(n)
    })
}

pub fn clipboard_clear() -> Result<(), &'static str> {
    with(|d| {
        d.clipboard.clear();
        d.clipboard_generation += 1;
        d.clipboard_mine = false;
    });
    Ok(())
}

pub fn clipboard_generation() -> Result<(u64, bool), &'static str> {
    Ok(with(|d| (d.clipboard_generation, d.clipboard_mine)))
}

pub fn clipboard_clear_if(generation: u64) -> Result<(), &'static str> {
    with(|d| {
        if !d.clipboard_mine || d.clipboard_generation != generation {
            return Err("clipboard kept the entry");
        }
        d.clipboard.clear();
        d.clipboard_generation += 1;
        d.clipboard_mine = false;
        Ok(())
    })
}
