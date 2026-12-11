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

//! What the pool and a token answer to the calls a session makes.

use serde_json::{json, Value};
use stark8::keccak::keccak256;

use super::{hex, word, Node, POOL};

impl Node {
    /// `count()` or `tail()`, as the pool that emitted the logs answers,
    /// plus what the test says the node has dropped.
    pub(super) fn count(&self, data: &str) -> u64 {
        let transfer = keccak256(shield_pool_chain::TRANSFER_TOPIC.as_bytes());
        let is_count = data == hex(&keccak256(b"count()")[..4]);
        assert!(is_count || data == hex(&keccak256(b"tail()")[..4]));
        let n = self.logs.iter().filter(|e| (e.topic == transfer) == is_count).count() as u64;
        n + if is_count { self.dropped.0 } else { self.dropped.1 }
    }
}

impl Node {
    pub(super) fn call(&self, call: &Value) -> Value {
        let (to, data) = (call["to"].as_str().unwrap(), call["data"].as_str().unwrap());
        let is = |signature: &str| data.starts_with(&hex(&keccak256(signature.as_bytes())[..4]));
        if to == hex(&shielded_pool_core::account::ENTRY_POINT) {
            assert!(is("getDepositInfo(address)") && data.ends_with(&hex(&POOL)[2..]));
            let (staked, wei, leaves) = self.stake;
            let words = [7, staked, wei, 86_400, leaves].map(word).concat();
            return json!(hex(&words));
        }
        if to != hex(&POOL) {
            assert!(is("decimals()"));
            return self.decimals.map_or(json!("0x"), |d| json!(hex(&word(d))));
        }
        let answer = if is("unit_of(address)") { self.unit_of } else { self.count(data) };
        json!(hex(&word(answer)))
    }
}
