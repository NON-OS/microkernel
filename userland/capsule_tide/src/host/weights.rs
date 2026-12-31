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
//! The memory the weights of a held model are read into.

use alloc::vec::Vec;
use tide_abi::errno;

/// `span` zero bytes, or ENOMEM when the heap has no such block: a second
/// program that opens a model the heap has room for once is told so, and
/// the engine goes on for the first.
pub fn room_for(span: u64) -> Result<Vec<u8>, i32> {
    let span = usize::try_from(span).map_err(|_| errno::ENOMEM)?;
    let mut file = Vec::new();
    file.try_reserve_exact(span).map_err(|_| errno::ENOMEM)?;
    file.resize(span, 0);
    Ok(file)
}
