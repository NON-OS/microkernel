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
//! The file of a fitted model, by the name of its digest: imported from the disk
//! plan as a model file is, the kernel holding it to its SHA-256 and to the
//! length a fit of the shape of the model has, then read whole.

use crate::volume::verified;
use alloc::vec;
use alloc::vec::Vec;
use nonos_libc::mk_data_read;

/// The most one read returns.
const READ: usize = 4 << 20;

/// The file named `name` whose SHA-256 is `sha256` and length `len`, if
/// the volume holds it or the plan has it to import; any refusal or failed
/// read is no file.
pub fn read(name: &[u8], sha256: &[u8; 32], len: usize) -> Option<Vec<u8>> {
    verified(name, sha256, len as u64).ok()?;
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
