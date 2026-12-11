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
//! One block number and hash: eth_getBlockByNumber without transaction
//! bodies, and the two fields read back from its answer object.

use alloc::vec::Vec;

use super::append::{append_dec_u64, append_quantity};
use super::hex_text::{hex_bytes, quantity};
use super::json_scan::string_field;

/// Block `number`, its transactions as hashes only.
pub fn request_block(number: u64, id: u64) -> Vec<u8> {
    let mut out = Vec::with_capacity(112);
    out.extend_from_slice(
        b"{\"jsonrpc\":\"2.0\",\"method\":\"eth_getBlockByNumber\",\"params\":[\"",
    );
    append_quantity(&mut out, number);
    out.extend_from_slice(b"\",false],\"id\":");
    append_dec_u64(&mut out, id);
    out.extend_from_slice(b"}");
    out
}

/// The block "number" and "hash" from the answer object; None for a
/// null result, or either field missing or malformed.
pub fn parse_block(obj: &[u8]) -> Option<(u64, [u8; 32])> {
    let number = quantity(string_field(obj, b"number")?)?;
    let hash = hex_bytes(string_field(obj, b"hash")?)?.try_into().ok()?;
    Some((number, hash))
}
