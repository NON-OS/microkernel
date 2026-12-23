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

//! The history key of a wallet, to the wallet that owns it.

use alloc::vec::Vec;

use crate::protocol::{encode_response, Request, EACCES, EINVAL, ENOENT};
use crate::store::{Store, StoreError};

/// `pid u32, wallet u32` in, the 32 bytes of the key out.
pub fn history_key(store: &mut Store, req: Request<'_>, sender_pid: u32) -> Vec<u8> {
    let Ok([a, b, c, d, e, f, g, h]) = <[u8; 8]>::try_from(req.payload) else {
        return encode_response(req.seq, EINVAL, &[]);
    };
    let named = u32::from_le_bytes([a, b, c, d]);
    let Some(pid) = crate::server::caller::resolve_caller(named, sender_pid) else {
        return encode_response(req.seq, EACCES, &[]);
    };
    let mut secret = match store.eth_secret(u32::from_le_bytes([e, f, g, h]), pid) {
        Ok(k) => k,
        Err(StoreError::AccessDenied) => return encode_response(req.seq, EACCES, &[]),
        Err(StoreError::NotFound) => return encode_response(req.seq, ENOENT, &[]),
        Err(_) => return encode_response(req.seq, EINVAL, &[]),
    };
    let mut key = crate::server::history_key::derive(&secret);
    crate::wipe::wipe(&mut secret[..]);
    let resp = encode_response(req.seq, 0, &key);
    crate::wipe::wipe(&mut key[..]);
    resp
}
