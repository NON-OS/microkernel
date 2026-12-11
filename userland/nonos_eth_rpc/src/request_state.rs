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

//! A contract runtime code and one of its storage words, at the latest
//! block.

use alloc::vec::Vec;

/// eth_getCode of `address`.
pub fn request_code(address: &[u8; 20], id: u64) -> Vec<u8> {
    let mut out = Vec::with_capacity(128);
    out.extend_from_slice(b"{\"jsonrpc\":\"2.0\",\"method\":\"eth_getCode\",\"params\":[\"");
    super::append::append_hex20(&mut out, address);
    out.extend_from_slice(b"\",\"latest\"],\"id\":");
    super::append::append_dec_u64(&mut out, id);
    out.extend_from_slice(b"}");
    out
}

/// eth_getStorageAt of `address` at `slot`.
pub fn request_storage(address: &[u8; 20], slot: &[u8; 32], id: u64) -> Vec<u8> {
    let mut out = Vec::with_capacity(208);
    out.extend_from_slice(b"{\"jsonrpc\":\"2.0\",\"method\":\"eth_getStorageAt\",\"params\":[\"");
    super::append::append_hex20(&mut out, address);
    out.extend_from_slice(b"\",\"");
    super::append::append_hex_bytes(&mut out, slot);
    out.extend_from_slice(b"\",\"latest\"],\"id\":");
    super::append::append_dec_u64(&mut out, id);
    out.extend_from_slice(b"}");
    out
}
