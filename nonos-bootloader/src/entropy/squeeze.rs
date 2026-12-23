// NØNOS Operating System
// Copyright (C) 2026 NØNOS Contributors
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

//! The last step of a collection: what the accumulator holds, drawn out under
//! the output domain. The accumulator could give the same bytes again, so it
//! and everything between it and the output is zero afterwards. Pure, so the
//! host proofs run this file.

use zeroize::Zeroize;

use super::types::DS_ENTROPY_OUTPUT;

pub fn squeeze(acc: &mut blake3::Hasher, out: &mut [u8; 64]) {
    let mut root = acc.finalize();
    let mut last = blake3::Hasher::new_derive_key(DS_ENTROPY_OUTPUT);
    last.update(root.as_bytes());
    let mut reader = last.finalize_xof();
    reader.fill(out);
    root.zeroize();
    last.zeroize();
    reader.zeroize();
    acc.zeroize();
}
