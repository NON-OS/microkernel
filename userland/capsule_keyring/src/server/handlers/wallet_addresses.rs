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

//! The addresses of further accounts of an HD wallet, to the wallet that
//! owns it: what a look for used accounts asks the chain about.
//!
//! Payload: caller pid (4) | root account id (4) | first index (4) |
//! count (4) | path (1): 0 for m/44'/60'/0'/0/index, 1 for the account's own
//! branch m/44'/60'/index'/0/0. Answer: 20 bytes an address, in order.

use alloc::vec::Vec;

use crate::protocol::{encode_response, Request, EACCES, EINVAL, ENOENT};
use crate::server::{caller, ethaddr, words_addresses};
use crate::store::{Store, StoreError};

pub fn wallet_addresses(store: &mut Store, req: Request<'_>, sender_pid: u32) -> Vec<u8> {
    let Some((head, [path @ (0 | 1)])) = req.payload.split_first_chunk::<16>() else {
        return encode_response(req.seq, EINVAL, &[]);
    };
    let le32 = |at: usize| u32::from_le_bytes([head[at], head[at + 1], head[at + 2], head[at + 3]]);
    let Some(pid) = caller::resolve_caller(le32(0), sender_pid) else {
        return encode_response(req.seq, EACCES, &[]);
    };
    let words = match store.shield_words(le32(4), pid) {
        Ok(w) => w,
        Err(StoreError::AccessDenied) => return encode_response(req.seq, EACCES, &[]),
        Err(StoreError::NotFound) => return encode_response(req.seq, ENOENT, &[]),
        Err(_) => return encode_response(req.seq, EINVAL, &[]),
    };
    let used = &words.indices[..(words.count as usize).min(words.indices.len())];
    let span = (le32(8), le32(12));
    match words_addresses::addresses(used, span, *path == 1, ethaddr::address_of) {
        Some(all) => encode_response(req.seq, 0, all.as_flattened()),
        None => encode_response(req.seq, EINVAL, &[]),
    }
}
