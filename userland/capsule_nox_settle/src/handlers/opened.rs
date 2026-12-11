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

//! OPENED: chain_hash(chain_id, txHash) -> the ChannelOpened event that
//! transaction emitted from the config Settlement. EAGAIN while it is not
//! mined (or its receipt is not that of this transaction); ENOENT if it
//! reverted or emitted none. A second host must prove the same event, or the
//! answer is EIO.

use alloc::vec::Vec;

use nonos_eth_rpc::request_receipt;
use nonos_nox_config::Contract;
use nonos_settle_proto::{confirmed, parse_chain_hash, receipt_logs, Opened, EINVAL, ENOENT};

use crate::settle::Settle;

pub fn opened(s: &mut Settle, body: &[u8]) -> Result<Vec<u8>, i32> {
    let ch = parse_chain_hash(body).ok_or(EINVAL)?;
    let settlement = s.live.usable(&mut s.rpc, ch.chain_id, Contract::Settlement)?;
    let ask = request_receipt(&ch.id, 1);
    let proof = |resp: &[u8]| {
        receipt_logs(resp, &ch.id)?
            .iter()
            .filter(|l| l.address == settlement)
            .find_map(|l| Opened::from_log(&l.topics, &l.data))
            .ok_or(ENOENT)
    };
    let first = s.rpc.call(ch.chain_id, &ask).and_then(|r| proof(&r));
    let open = confirmed(first, || s.rpc.call_second(ch.chain_id, &ask).and_then(|r| proof(&r)))?;
    Ok(open.encode().to_vec())
}
