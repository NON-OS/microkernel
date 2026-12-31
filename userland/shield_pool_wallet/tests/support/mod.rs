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

//! A node for the tests: it holds the logs of one pool by block and answers
//! `eth_blockNumber` and `eth_getLogs` as a node does.

pub mod abi;
mod calls;
pub mod world;

use serde_json::{json, Value};
use shield_pool_wallet::Chain;
use stark8::keccak::keccak256;

pub const POOL: [u8; 20] = [0x70; 20];

pub struct Entry {
    pub block: u64,
    pub address: [u8; 20],
    pub topic: [u8; 32],
    pub index: u64,
    pub data: Vec<u8>,
}

#[derive(Default)]
pub struct Node {
    pub head: u64,
    pub logs: Vec<Entry>,
    pub asked: Vec<String>,
    /// Refuse the request with this number, counted from 1.
    pub fail_at: Option<usize>,
    /// The most blocks this node serves the logs of, as its error says.
    pub widest: Option<u64>,
    /// Transfers and payments the pool holds and this node returns no log of.
    pub dropped: (u64, u64),
    /// What the pool stores for the token, and what the token says.
    pub unit_of: u64,
    pub decimals: Option<u64>,
    /// What the EntryPoint says of the pool: staked, the wei, the time it leaves.
    pub stake: (u64, u64, u64),
}

pub fn hex(bytes: &[u8]) -> String {
    format!("0x{}", bytes.iter().map(|b| format!("{b:02x}")).collect::<String>())
}

pub fn word(v: u64) -> [u8; 32] {
    let mut w = [0u8; 32];
    w[24..].copy_from_slice(&v.to_be_bytes());
    w
}

fn quantity(v: &Value) -> u64 {
    u64::from_str_radix(v.as_str().unwrap().trim_start_matches("0x"), 16).unwrap()
}

impl Node {
    pub fn log(&mut self, block: u64, signature: &str, index: u64, data: Vec<u8>) {
        let topic = keccak256(signature.as_bytes());
        self.logs.push(Entry { block, address: POOL, topic, index, data });
        self.head = self.head.max(block);
    }

    fn logs(&self, filter: &Value) -> Value {
        let (from, to) = (quantity(&filter["fromBlock"]), quantity(&filter["toBlock"]));
        let topic = filter["topics"][0].as_str().unwrap();
        let address = filter["address"].as_str().unwrap();
        let hit = |e: &&Entry| {
            (from..=to).contains(&e.block) && hex(&e.topic) == topic && hex(&POOL) == address
        };
        let one = |e: &Entry| {
            json!({"address": hex(&e.address), "topics": [hex(&e.topic), hex(&word(e.index))],
                   "data": hex(&e.data), "blockNumber": format!("0x{:x}", e.block),
                   "transactionHash": hex(&[0x11; 32]), "removed": false})
        };
        Value::Array(self.logs.iter().filter(hit).map(one).collect())
    }
}

impl Chain for Node {
    fn ask(&mut self, body: &[u8]) -> Result<Vec<u8>, String> {
        let req: Value = serde_json::from_slice(body).map_err(|e| e.to_string())?;
        self.asked.push(req["method"].as_str().unwrap().to_string());
        if self.fail_at == Some(self.asked.len()) {
            return Err(String::from("the circuit closed"));
        }
        let blocks = &req["params"][0];
        let wide =
            |most: u64| quantity(&blocks["toBlock"]) - quantity(&blocks["fromBlock"]) >= most;
        if req["method"] == "eth_getLogs" && self.widest.is_some_and(wide) {
            let error = json!({"code": -32005, "message": "block range too large"});
            return Ok(
                serde_json::to_vec(&json!({"jsonrpc": "2.0", "id": 1, "error": error})).unwrap()
            );
        }
        let result = match req["method"].as_str().unwrap() {
            "eth_blockNumber" => json!(format!("0x{:x}", self.head)),
            "eth_getLogs" => self.logs(&req["params"][0]),
            "eth_call" => self.call(&req["params"][0]),
            other => return Err(format!("no method {other}")),
        };
        Ok(serde_json::to_vec(&json!({"jsonrpc": "2.0", "id": req["id"], "result": result}))
            .unwrap())
    }
}
