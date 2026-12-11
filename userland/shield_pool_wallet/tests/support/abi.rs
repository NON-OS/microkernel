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

//! The data of the two logs, encoded as the pool emits them.

use super::word;

/// The data of a `Pay` log: the commitment, the asset, the ciphertext.
pub fn pay_data(cm: &[u8; 32], asset: &[u8; 20], payment: &[u8]) -> Vec<u8> {
    let mut out = cm.to_vec();
    out.extend([0u8; 12]);
    out.extend(asset);
    out.extend(word(96));
    out.extend(bytes(payment));
    out
}

/// The data of a `Transfer` log: the record, the indices.
pub fn transfer_data(record: &[u8], idx: &[u64]) -> Vec<u8> {
    let body = bytes(record);
    let mut out = word(64).to_vec();
    out.extend(word(64 + body.len() as u64));
    out.extend(body);
    out.extend(word(idx.len() as u64));
    idx.iter().for_each(|i| out.extend(word(*i)));
    out
}

fn bytes(b: &[u8]) -> Vec<u8> {
    let mut out = word(b.len() as u64).to_vec();
    out.extend(b);
    out.resize(out.len() + (32 - b.len() % 32) % 32, 0);
    out
}
