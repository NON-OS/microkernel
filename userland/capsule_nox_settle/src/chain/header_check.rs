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

//! A block header believed only when it hashes to the hash the answer
//! names, its state root read from those hashed bytes. Devnet builds anchor
//! the local test chain this way (anchor.rs). No network here, so the host
//! proofs mount this file as it is.

use nonos_eth_proof::{keccak, list_items, single, Item};
use nonos_eth_rpc::{header_rlp, parse_block};
use nonos_settle_proto::EPROTO;

/// A header field index: the state root is field 3.
const STATE_ROOT: usize = 3;

/// The hash and state root of the header in `obj`, a block answer that must
/// be block `number`.
pub fn header_root(obj: &[u8], number: u64) -> Result<([u8; 32], [u8; 32]), i32> {
    let rlp = header_rlp(obj).ok_or(EPROTO)?;
    let hash = keccak(&rlp);
    match parse_block(obj) {
        Some((n, named)) if n == number && named == hash => {}
        _ => return Err(EPROTO),
    }
    let list = single(&rlp).map_err(|_| EPROTO)?;
    let mut fields = [Item::EMPTY; 32];
    list_items(list.body, &mut fields).map_err(|_| EPROTO)?;
    let root = fields.get(STATE_ROOT).filter(|f| !f.list).ok_or(EPROTO)?;
    Ok((hash, root.body.try_into().map_err(|_| EPROTO)?))
}
