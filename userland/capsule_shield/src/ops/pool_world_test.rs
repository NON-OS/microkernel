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

//! A pool held as its logs, answering the head, a page of logs, count(),
//! tail(), root(uint256) and queued(uint256) as an honest node does. A
//! copy with one log changed is a hostile host.

use std::collections::BTreeMap;

use nonos_eth_rpc::string_field;
use shield_pool_wallet::Pool;
use stark8::keccak::keccak256;

#[path = "pool_world_make_test.rs"]
pub(super) mod make;
pub(super) use make::open;

pub(super) const PAY: &str = "Pay(uint256,bytes32,address,bytes)";
pub(super) const TRANSFER: &str = "Transfer(uint256,bytes,uint256[])";
pub(super) const HERE: Pool = Pool { chain_id: 1, address: [0x70; 20] };
pub(super) const ALICE: &str =
    "abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon abandon about";
pub(super) const BOB: &str =
    "legal winner thank year wave sausage worth useful legal winner thank yellow";

#[derive(Clone)]
pub(super) struct Entry {
    pub(super) block: u64,
    pub(super) topic: &'static str,
    pub(super) index: u64,
    pub(super) data: Vec<u8>,
}

/// The logs, and the root and the queue the pool holds for them.
#[derive(Clone, Default)]
pub(super) struct World {
    pub(super) logs: Vec<Entry>,
    pub(super) root: [u8; 32],
    pub(super) queue: BTreeMap<u64, [u8; 32]>,
    /// What the pool keeps: receiver, asset and amount.
    pub(super) owed: Vec<([u8; 20], [u8; 20], u64)>,
    /// The queue indices asked, in order.
    pub(super) asked: Vec<u64>,
}

pub(super) fn hex(b: &[u8]) -> String {
    format!("0x{}", b.iter().map(|x| format!("{x:02x}")).collect::<String>())
}

pub(super) fn word(v: u64) -> [u8; 32] {
    let mut w = [0u8; 32];
    w[24..].copy_from_slice(&v.to_be_bytes());
    w
}

fn number(text: &[u8]) -> u64 {
    u64::from_str_radix(String::from_utf8_lossy(text).trim_start_matches("0x"), 16).unwrap_or(0)
}

impl World {
    fn of(&self, topic: &str) -> u64 {
        self.logs.iter().filter(|e| e.topic == topic).count() as u64
    }

    fn page(&self, body: &[u8]) -> String {
        let (from, to) = (string_field(body, b"fromBlock"), string_field(body, b"toBlock"));
        let (from, to) = (number(from.unwrap_or_default()), number(to.unwrap_or_default()));
        let asked = String::from_utf8_lossy(body).into_owned();
        let one = |e: &Entry| {
            let topic = hex(&keccak256(e.topic.as_bytes()));
            format!(
                "{{\"address\":\"{}\",\"topics\":[\"{topic}\",\"{}\"],\"data\":\"{}\",\
                 \"blockNumber\":\"0x{:x}\",\"transactionHash\":\"{}\",\"removed\":false}}",
                hex(&HERE.address),
                hex(&word(e.index)),
                hex(&e.data),
                e.block,
                hex(&[0x11; 32])
            )
        };
        let hit = |e: &&Entry| {
            (from..=to).contains(&e.block) && asked.contains(&hex(&keccak256(e.topic.as_bytes())))
        };
        format!("[{}]", self.logs.iter().filter(hit).map(one).collect::<Vec<_>>().join(","))
    }

    fn call(&mut self, data: &[u8]) -> String {
        let data = String::from_utf8_lossy(data).into_owned();
        let is = |s: &str| data.starts_with(&hex(&keccak256(s.as_bytes())[..4]));
        let arg = number(data.get(data.len().saturating_sub(16)..).unwrap_or("").as_bytes());
        let w = match () {
            _ if is("count()") => word(self.of(TRANSFER)),
            _ if is("tail()") => word(self.of(PAY)),
            _ if is("root(uint256)") => self.root,
            _ if is("queued(uint256)") => {
                self.asked.push(arg);
                self.queue.get(&arg).copied().unwrap_or_default()
            }
            _ if is("owed(address,address)") => {
                let of = |e: &&([u8; 20], [u8; 20], u64)| {
                    data.get(34..74) == hex(&e.0).get(2..) && data.get(98..) == hex(&e.1).get(2..)
                };
                word(self.owed.iter().find(of).map_or(0, |e| e.2))
            }
            _ => return String::from("\"0x\""),
        };
        format!("\"{}\"", hex(&w))
    }

    /// The answer to one request, as a node gives it.
    pub(super) fn answer(&mut self, body: &[u8]) -> Vec<u8> {
        let head = self.logs.iter().map(|e| e.block).max().unwrap_or(5);
        let result = match string_field(body, b"method").unwrap_or_default() {
            b"eth_blockNumber" => format!("\"0x{head:x}\""),
            b"eth_getLogs" => self.page(body),
            _ => self.call(string_field(body, b"data").unwrap_or_default()),
        };
        format!("{{\"jsonrpc\":\"2.0\",\"id\":1,\"result\":{result}}}").into_bytes()
    }
}
