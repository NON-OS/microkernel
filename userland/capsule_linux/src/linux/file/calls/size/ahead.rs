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

//! What readahead answers for a descriptor, as Linux answers it: a hint for
//! a regular file (a store file or a memfd), which the store meets on each
//! read anyway, so nothing is fetched early; EINVAL for any other open
//! descriptor; EBADF for none. Pure, so the host proofs hold it.

use crate::linux::guest::Kind;

/// Ok for a descriptor readahead takes, else the errno it answers.
pub fn readahead_answer(kind: Option<Kind>, ebadf: i64, einval: i64) -> Result<(), i64> {
    match kind {
        None | Some(Kind::Free) => Err(ebadf),
        Some(Kind::File | Kind::Memfd) => Ok(()),
        Some(_) => Err(einval),
    }
}
