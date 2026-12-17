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

//! READ: one view of the table, on a config contract that passed its
//! checks; the raw ABI return as words. A view settle_proto `two_hosts`
//! names is read again from a second host, and EIO when the two differ;
//! orderOf is proven from storage instead (order_proven.rs).

use alloc::vec::Vec;

use nonos_settle_proto::{
    agreed, read_reply, two_hosts, view, view_calldata, PoolSource, Read, EFBIG, EINVAL, ENOENT,
    EPROTO,
};

use super::order_proven::{order_of, ORDER_OF};
use crate::chain::{eth_call, eth_calls_at};
use crate::settle::Settle;

pub fn read(s: &mut Settle, body: &[u8]) -> Result<Vec<u8>, i32> {
    let r = Read::parse(body).ok_or(EINVAL)?;
    let v = view(r.view).ok_or(EINVAL)?;
    let data = view_calldata(v, &r.args).ok_or(EINVAL)?;
    let pool = PoolSource::for_view(r.view);
    if pool.is_some_and(|source| source.pin(r.chain_id).is_none()) {
        return Err(ENOENT);
    }
    if r.view == ORDER_OF {
        let [order_id] = r.args.as_slice() else { return Err(EINVAL) };
        return read_reply(&order_of(s, r.chain_id, order_id)?).ok_or(EFBIG);
    }
    let at = s.live.usable(&mut s.rpc, r.chain_id, v.contract)?;
    let ret = eth_call(&mut s.rpc, r.chain_id, &at, data.clone())?;
    if two_hosts(r.view) {
        agreed(&ret, &eth_calls_at(&mut s.rpc, r.chain_id, &[(at, data)], true)?)?;
    }
    let (words, []) = ret.as_chunks::<32>() else { return Err(EPROTO) };
    if pool.is_some() && words.len() != 1 {
        return Err(EPROTO);
    }
    read_reply(words).ok_or(EFBIG)
}
