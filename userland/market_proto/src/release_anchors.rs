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

//! What `OP_GET_RELEASE` carries after the validator: the validation time,
//! the escrow fields (chunk root and length), then the proof anchors as a
//! four-byte count, at most `MAX_PROOF_ANCHORS`, and that many 32-byte
//! values. The anchors end the reply: a reply without them, cut inside
//! them, or with bytes past them is refused.

use alloc::vec::Vec;

use super::lp::{lp, skip, u32_at};

/// The most proof anchors a release carries, as the marketplace ABI bounds.
pub const MAX_PROOF_ANCHORS: usize = 8;

const ANCHOR: usize = 32;
const ESCROW: usize = 32 + 8;

/// From the validator at `at` to the end: the 40 escrow bytes and the
/// proof anchors.
pub(crate) fn tail(body: &[u8], at: usize) -> Option<(&[u8], Vec<[u8; 32]>)> {
    let (_, at) = lp(body, at)?;
    let escrow_at = skip(body, at, 8)?;
    let at = skip(body, escrow_at, ESCROW)?;
    let escrow = body.get(escrow_at..at)?;
    let n = usize::try_from(u32_at(body, at)?).ok()?;
    (n <= MAX_PROOF_ANCHORS).then_some(())?;
    let values = body.get(at.checked_add(4)?..)?;
    (values.len() == n.checked_mul(ANCHOR)?).then_some(())?;
    let anchors = values.chunks_exact(ANCHOR).map(|c| c.try_into().ok());
    Some((escrow, anchors.collect::<Option<Vec<[u8; 32]>>>()?))
}
