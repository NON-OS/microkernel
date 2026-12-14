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

//! A public node is a pool of nodes: the one that names the head may be
//! ahead of the one that answers the next read, which then refuses a block
//! it does not hold yet. A sync reads a few blocks under the head and asks
//! the pool its counts at that block, so such a node is read whole.

mod support;

use shield_pool_wallet::Chain;
use shielded_pool_core::note::ETH;
use shielded_pool_core::transfer::Action;
use support::world::{held, paid_pool, settles, TOKEN};
use support::Node;

/// Answers the head of `inner`, and reads as a node two blocks behind it:
/// a read of a later block, logs or a call, is an error, as a lagging node
/// of a load balancer answers it.
struct Lagging(Node);

impl Chain for Lagging {
    fn ask(&mut self, body: &[u8]) -> Result<Vec<u8>, String> {
        let req: serde_json::Value = serde_json::from_slice(body).map_err(|e| e.to_string())?;
        let p = &req["params"];
        let block = match req["method"].as_str() {
            Some("eth_getLogs") => p[0]["toBlock"].as_str(),
            Some("eth_call") => p[1].as_str(),
            _ => None,
        };
        let held = self.0.head + 1;
        let number = block.and_then(|b| u64::from_str_radix(b.trim_start_matches("0x"), 16).ok());
        if block == Some("latest") || number.is_some_and(|n| n > held) {
            let error = serde_json::json!({"code": -32000, "message": "header not found"});
            return Ok(serde_json::to_vec(
                &serde_json::json!({"jsonrpc": "2.0", "id": req["id"], "error": error}),
            )
            .unwrap());
        }
        self.0.ask(body)
    }
}

#[test]
fn a_node_behind_its_own_head_is_read_whole() {
    let (node, mut alice, _) = paid_pool();
    let mut lagging = Lagging(node);
    let read = alice.sync(&mut lagging, &|_, _| {}).unwrap();
    assert_eq!((read.head, read.events), (12_000, 4));
    assert_eq!(alice.held(), [held(ETH, 0, 12, 2), held(TOKEN, 0, 9, 1)]);
    settles(&mut lagging.0, 12_001, &alice, ETH, Action::Insert);
    assert_eq!(alice.sync(&mut lagging, &|_, _| {}).unwrap().events, 1);
    assert_eq!(alice.held(), [held(ETH, 12, 0, 2), held(TOKEN, 9, 0, 1)]);
}
