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

//! The challenge sent with a request to the TPM.

use nonos_libc::random_fill;

/// Thirty-two bytes from the generator of the kernel, which any program may
/// ask for, or `None` when it gave none. Nothing weaker takes their place: an
/// answer to a challenge that can be guessed may be an old one.
pub fn challenge() -> Option<[u8; 32]> {
    let mut c = [0u8; 32];
    (random_fill(&mut c) == c.len() as i64).then_some(c)
}
