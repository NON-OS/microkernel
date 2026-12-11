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

//! `store_word_in_asid`: writes one aligned `u64` into an address space, so
//! the word lies in one page and is written whole or refused whole.

use super::error::StoreError;
use super::store::store_in_asid;

const WORD: u64 = core::mem::size_of::<u64>() as u64;

/// Write one u64 at `va` in the address space `asid`, as the CPU would
/// store it there. `va` must be a multiple of eight: an aligned word lies in
/// one page, so it is written whole or refused whole.
pub fn store_word_in_asid(asid: u32, va: u64, value: u64) -> Result<(), StoreError> {
    if !va.is_multiple_of(WORD) {
        return Err(StoreError::Misaligned);
    }
    store_in_asid(asid, va, &value.to_ne_bytes())
}
