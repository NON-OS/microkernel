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

//! Padding, from version 3: once the session runs, the plaintext of every
//! sealed frame is `type | u16 body length | body | zero bytes`, and its
//! whole size is one of `BUCKETS`. A keystroke, its echo, a window change,
//! a signal and a `KEEPALIVE` all take the smallest bucket, so the length
//! field on the wire says only that a frame is small or bulk.

use crate::limits::MAX_DATA;
use crate::{Kind, WireError};

/// The type byte and the `u16` body length in front of the body.
pub const HEAD: usize = 3;
/// The sizes a padded plaintext may have. Every interactive frame fits the
/// first; the last holds the largest `INPUT`, `OUTPUT` or `RECORD`.
pub const BUCKETS: [usize; 3] = [256, 2048, HEAD + MAX_DATA];
/// The largest body the smallest bucket holds.
pub const SMALL_BODY: usize = BUCKETS[0] - HEAD;

/// The padded size for a body of `body_len` bytes.
pub fn padded_len(body_len: usize) -> Result<usize, WireError> {
    let need = body_len.checked_add(HEAD).ok_or(WireError::Oversize)?;
    BUCKETS.into_iter().find(|&b| b >= need).ok_or(WireError::Oversize)
}

/// Writes `kind`, the body length, `body` and zero padding into `out`,
/// which must be exactly `padded_len(body.len())` bytes.
pub fn pad(kind: Kind, body: &[u8], out: &mut [u8]) -> Result<(), WireError> {
    if out.len() != padded_len(body.len())? {
        return Err(WireError::NoRoom);
    }
    let n = u16::try_from(body.len()).map_err(|_| WireError::Oversize)?;
    out[0] = kind.byte();
    out[1..HEAD].copy_from_slice(&n.to_le_bytes());
    out[HEAD..HEAD + body.len()].copy_from_slice(body);
    out[HEAD + body.len()..].fill(0);
    Ok(())
}

/// The type byte and body of a padded plaintext. Refused unless its size
/// is a bucket, the body fits, and every padding byte is zero.
pub fn unpad(inner: &[u8]) -> Result<(u8, &[u8]), WireError> {
    if !BUCKETS.contains(&inner.len()) {
        return Err(WireError::Short);
    }
    let n = usize::from(u16::from_le_bytes([inner[1], inner[2]]));
    if n > inner.len() - HEAD {
        return Err(WireError::Short);
    }
    let pad = inner[HEAD + n..].iter().fold(0u8, |a, b| a | b);
    if pad != 0 {
        return Err(WireError::Reserved);
    }
    Ok((inner[0], &inner[HEAD..HEAD + n]))
}
