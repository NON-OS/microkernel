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

//! A payment that lands between the read of the logs and the read of the
//! counts: the pool counts it at the newest block, the logs read do not
//! hold it. The counts are asked at the block the logs were read to, so
//! the history read is kept and the payment is read by the next sync.

mod support;

use shield_pool_wallet::Chain;
use shielded_pool_core::note::ETH;
use shielded_pool_core::transfer::Action;
use support::world::{held, paid_pool, settles, TOKEN};
use support::Node;

/// `inner`, whose pool at "latest" holds one more payment than its logs.
struct Ahead(Node);

impl Chain for Ahead {
    fn ask(&mut self, body: &[u8]) -> Result<Vec<u8>, String> {
        let req: serde_json::Value = serde_json::from_slice(body).map_err(|e| e.to_string())?;
        let reply = self.0.ask(body)?;
        if req["method"] != "eth_call" || req["params"][1] != "latest" {
            return Ok(reply);
        }
        let mut v: serde_json::Value = serde_json::from_slice(&reply).map_err(|e| e.to_string())?;
        let word = v["result"].as_str().unwrap_or("0x").trim_start_matches("0x").to_string();
        let n = u128::from_str_radix(&word, 16).map_err(|e| e.to_string())?;
        v["result"] = serde_json::json!(format!("0x{:064x}", n + 1));
        serde_json::to_vec(&v).map_err(|e| e.to_string())
    }
}

#[test]
fn a_payment_after_the_logs_read_keeps_the_history() {
    let (node, mut alice, _) = paid_pool();
    let mut ahead = Ahead(node);
    let read = alice.sync(&mut ahead, &|_, _| {}).unwrap();
    assert_eq!((read.head, read.events), (12_000, 4));
    assert_eq!(alice.held(), [held(ETH, 0, 12, 2), held(TOKEN, 0, 9, 1)]);
    settles(&mut ahead.0, 12_001, &alice, ETH, Action::Insert);
    assert_eq!(alice.sync(&mut ahead, &|_, _| {}).unwrap().events, 1);
    assert_eq!(alice.held(), [held(ETH, 12, 0, 2), held(TOKEN, 9, 0, 1)]);
}
