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
//! The digests the ABI defines over token streams.

use nonos_hash::Sha256;

const PREFIX_DOMAIN: &[u8] = b"tide.prefix.v1";

fn feed(h: &mut Sha256, tokens: impl IntoIterator<Item = u32>) {
    tokens.into_iter().for_each(|t| h.update(&t.to_le_bytes()));
}

/// SHA-256 of a token stream, each token as u32 LE: the input of the receipt and
/// output digests.
pub fn token_digest(tokens: impl IntoIterator<Item = u32>) -> [u8; 32] {
    let mut h = Sha256::new();
    feed(&mut h, tokens);
    h.finalize()
}

/// The id of a shared prefix: the same tokens on the same model are one prefix,
/// whichever agent put them first.
pub fn prefix_id(model_sha256: &[u8; 32], tokens: impl IntoIterator<Item = u32>) -> [u8; 32] {
    let mut h = Sha256::new();
    h.update(PREFIX_DOMAIN);
    h.update(model_sha256);
    feed(&mut h, tokens);
    h.finalize()
}
