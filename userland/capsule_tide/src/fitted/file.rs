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
//! The file of a fitted model on the data volume, by the name of its digest, read
//! whole when it is no longer than a file of the shape of the model can be.

use alloc::vec;
use alloc::vec::Vec;
use nonos_libc::{mk_data_read, mk_data_stat};

/// The most one read returns.
const READ: usize = 4 << 20;

/// The file named `name`, if the volume has it and it is at most `most`
/// bytes; any read that fails is no file.
pub fn read(name: &[u8], most: u64) -> Option<Vec<u8>> {
    let len = u64::try_from(mk_data_stat(name)).ok().filter(|l| *l <= most)?;
    let len = usize::try_from(len).ok()?;
    let mut out = vec![0u8; len];
    let mut at = 0;
    while at < len {
        let end = (at + READ).min(len);
        match mk_data_read(name, at as u64, &mut out[at..end]) {
            got if got > 0 => at += got as usize,
            _ => return None,
        }
    }
    Some(out)
}
