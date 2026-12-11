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
//! HEAD: chain_id u64 -> the number and hash of the block HEAD_DEPTH below
//! the host newest. A registration names it as refBlock, and the bond
//! contract reads the same hash by blockhash(), so a host that answered
//! another hash costs only a registration whose estimate reverts.

use alloc::vec::Vec;

use nonos_eth_rpc::{object_for_id, parse_block, parse_u64, request_block, request_block_number};
use nonos_settle_proto::{Head, EINVAL, EPROTO, HEAD_DEPTH};

use crate::settle::Settle;

pub fn head(s: &mut Settle, body: &[u8]) -> Result<Vec<u8>, i32> {
    let chain_id = u64::from_le_bytes(body.try_into().map_err(|_| EINVAL)?);
    let newest = parse_u64(&s.rpc.call(chain_id, &request_block_number(1))?).ok_or(EPROTO)?;
    let want = newest.checked_sub(HEAD_DEPTH).ok_or(EPROTO)?;
    let resp = s.rpc.call(chain_id, &request_block(want, 2))?;
    let (number, hash) = object_for_id(&resp, 2).and_then(parse_block).ok_or(EPROTO)?;
    (number == want).then(|| Head { number, hash }.encode().to_vec()).ok_or(EPROTO)
}
