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

//! Every answer reader in nonos_eth_rpc on bytes a node chose: the HTTP
//! framing, the batch object for an id, quantities, words, hashes, the
//! receipt, the logs and the proof nodes. No reader panics, and what each
//! hands back lies inside what it was given or is a fixed-size value.

#![no_main]

use libfuzzer_sys::fuzz_target;
use nonos_eth_rpc::*;

fn inside(outer: &[u8], inner: &[u8]) -> bool {
    let (o, i) = (outer.as_ptr() as usize, inner.as_ptr() as usize);
    inner.is_empty() || (i >= o && i + inner.len() <= o + outer.len())
}

fuzz_target!(|data: &[u8]| {
    let Some((&pick, resp)) = data.split_first() else { return };
    let _ = http_answer(resp);
    let _ = broadcast_error(resp);
    if let Some(RpcError::Message(message)) = rpc_error(resp) {
        assert!(inside(resp, message), "an error message outside the reply");
    }
    for id in [0u64, 1, 2, u64::from(pick), u64::MAX] {
        if let Some(obj) = object_for_id(resp, id) {
            assert!(inside(resp, obj), "an object outside the reply");
            let _ = parse_quantity32(obj);
            let _ = parse_u64(obj);
            let _ = parse_hash32(obj);
            let _ = parse_call_word(obj, usize::from(pick % 8));
            let _ = parse_fee_history(obj);
        }
    }
    let _ = parse_quantity32(resp);
    let _ = parse_u64(resp);
    let _ = parse_hash32(resp);
    let _ = parse_call_word(resp, usize::from(pick));
    let _ = parse_receipt_ok(resp);
    let _ = parse_receipt_block(resp);
    let _ = parse_receipt_for(resp, &[pick; 32]);
    if let Some(logs) = parse_logs(resp) {
        assert!(logs.len() <= resp.len(), "more logs than bytes");
    }
    let _ = parse_receipt_logs(resp);
    if let Some(p) = parse_proof(resp, usize::from(pick % 4)) {
        assert!(p.account.len() <= PROOF_NODES_MAX && p.storage.len() <= usize::from(pick % 4));
        let mut all = p.storage.iter().flat_map(|(_, n)| n).chain(&p.account);
        assert!(all.all(|n| n.len() <= PROOF_NODE_BYTES_MAX && n.len() <= resp.len()));
    }
});
