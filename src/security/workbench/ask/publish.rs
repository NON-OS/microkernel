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

//! What a publish ask holds beyond its widening: the name of the app, held
//! to what the strip shows verbatim, and the binding of its answer to the
//! digest and nonce it was asked with.

/// The longest app name a publish ask carries.
pub const MAX_APP: usize = 32;

/// `raw` copied into `out`, and its length; None when it is empty, longer
/// than `MAX_APP`, or holds a byte outside printable ASCII, a quote or a
/// backslash. So the name shows verbatim between the quotes of the strip,
/// and no name can close the quote and word the rest of the line.
pub fn app_named(raw: &[u8], out: &mut [u8; MAX_APP]) -> Option<usize> {
    if raw.is_empty() || raw.len() > MAX_APP {
        return None;
    }
    for (i, &b) in raw.iter().enumerate() {
        if !(b' '..=b'~').contains(&b) || b == b'"' || b == b'\\' {
            return None;
        }
        out[i] = b;
    }
    Some(raw.len())
}

/// The first eight bytes of `digest` as one word, most significant first,
/// as the strip and the decision record show it.
pub(super) fn digest_prefix(digest: &[u8; 32]) -> u64 {
    let mut word = [0u8; 8];
    word.copy_from_slice(&digest[..8]);
    u64::from_be_bytes(word)
}

/// Whether an answer collected with `digest` and `nonce` is the answer to
/// the ask made with `asked_digest` and `asked_nonce`: both whole, both
/// equal.
pub(super) fn binds(
    asked_digest: &[u8; 32],
    asked_nonce: &[u8; 16],
    digest: &[u8; 32],
    nonce: &[u8; 16],
) -> bool {
    asked_digest == digest && asked_nonce == nonce
}
