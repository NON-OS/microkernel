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

//! The local fork over plain HTTP: the one way the session asks it, and the
//! calls that move it on. anvil alone answers the calls named anvil_.

use std::io::{Read, Write};
use std::net::{SocketAddr, TcpStream};
use std::time::Duration;

use nonos_nox_config::{pin_matches, Pin};
use serde_json::{json, Value};
use shield_pool_wallet::{Call, Chain};
use stark8::keccak::keccak256;

pub const CHAIN: u64 = 31_337;
const NODE: &str = "NOX_SHIELD_NODE";
/// The listed pair, whose NOX the fork lends (nox/vyper/tools/devnet.py PAIR).
const PAIR: &str = "0x07ce5889d2eb681af3bd61db24ab2602c502bd1b";
const TEN_ETH: &str = "0x8ac7230489e80000";
/// Under the cap of one transaction, 2^24.
const GAS: &str = "0xf42400";

pub struct Fork {
    at: SocketAddr,
}

/// The address `url` names, if it is http on the loopback with a port.
pub fn loopback(url: &str) -> Option<SocketAddr> {
    let at = url.strip_prefix("http://")?.trim_end_matches('/');
    let at = at.replacen("localhost:", "127.0.0.1:", 1);
    at.parse::<SocketAddr>().ok().filter(|at| at.ip().is_loopback())
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().fold(String::from("0x"), |s, b| s + &format!("{b:02x}"))
}

fn bytes(text: &str) -> Vec<u8> {
    let digits = text.strip_prefix("0x").expect("hex");
    let pair = |i| u8::from_str_radix(&digits[i..i + 2], 16).expect("hex");
    (0..digits.len()).step_by(2).map(pair).collect()
}

fn number(v: &Value) -> u128 {
    let text = v.as_str().expect("a number").trim_start_matches("0x");
    u128::from_str_radix(text, 16).expect("a number")
}

/// The call of `signature`, whose arguments are all addresses.
pub fn calldata(signature: &[u8], args: &[[u8; 20]]) -> Vec<u8> {
    let mut data = keccak256(signature)[..4].to_vec();
    for a in args {
        data.extend([0u8; 12]);
        data.extend(a);
    }
    data
}

impl Fork {
    /// The node NOX_SHIELD_NODE names, once it answers as chain 31337.
    pub fn from_env() -> Fork {
        let url = std::env::var(NODE).unwrap_or_else(|_| panic!("{NODE} names no node"));
        let at = loopback(&url).expect("the node is on the loopback of this machine");
        let mut fork = Fork { at };
        assert_eq!(number(&fork.rpc("eth_chainId", json!([]))), u128::from(CHAIN));
        fork
    }

    fn rpc(&mut self, method: &str, params: Value) -> Value {
        let body = json!({"jsonrpc": "2.0", "id": 1, "method": method, "params": params});
        let reply = self.ask(body.to_string().as_bytes()).expect("the node answers");
        let mut reply: Value = serde_json::from_slice(&reply).expect("JSON");
        assert!(reply.get("error").is_none(), "{method}: {}", reply["error"]);
        reply["result"].take()
    }

    /// The code at `pin` is the runtime the config pins.
    pub fn holds_the_pinned_code(&mut self, pin: &Pin) {
        let code = self.rpc("eth_getCode", json!([hex(&pin.address), "latest"]));
        let mut code = bytes(code.as_str().expect("code"));
        assert!(pin_matches(pin, None, &mut code, keccak256), "another contract is there");
    }

    pub fn fund(&mut self, who: [u8; 20]) {
        self.rpc("anvil_setBalance", json!([hex(&who), TEN_ETH]));
        self.rpc("anvil_impersonateAccount", json!([hex(&who)]));
    }

    /// Ten whole NOX from the listed pair, on this node alone.
    pub fn give_nox(&mut self, nox: &[u8; 20], who: [u8; 20]) {
        let pair: [u8; 20] = bytes(PAIR).try_into().expect("an address");
        self.fund(pair);
        let mut data = calldata(b"transfer(address,uint256)", &[who]);
        data.extend([0u8; 16]);
        data.extend((10 * 10u128.pow(18)).to_be_bytes());
        self.send(pair, &Call { to: *nox, value: 0, data });
    }

    pub fn set_code(&mut self, at: [u8; 20], code: &str) {
        self.rpc("anvil_setCode", json!([hex(&at), code]));
    }

    pub fn balance(&mut self, who: [u8; 20]) -> u128 {
        number(&self.rpc("eth_getBalance", json!([hex(&who), "latest"])))
    }

    /// The node estimates no gas for `call`: it would revert.
    pub fn refuses(&mut self, from: [u8; 20], call: &Call) {
        let tx = json!({"from": hex(&from), "to": hex(&call.to), "data": hex(&call.data)});
        let body = json!({"jsonrpc": "2.0", "id": 1, "method": "eth_estimateGas", "params": [tx]});
        let reply = self.ask(body.to_string().as_bytes()).expect("the node answers");
        let reply: Value = serde_json::from_slice(&reply).expect("JSON");
        assert!(reply.get("error").is_some(), "the claim would go through");
    }

    /// `call` from the impersonated `from`, mined and not reverted.
    pub fn send(&mut self, from: [u8; 20], call: &Call) {
        let tx = json!({"from": hex(&from), "to": hex(&call.to), "gas": GAS,
                        "value": format!("{:#x}", call.value), "data": hex(&call.data)});
        let hash = self.rpc("eth_sendTransaction", json!([tx]));
        for _ in 0..200 {
            let receipt = self.rpc("eth_getTransactionReceipt", json!([hash]));
            if !receipt.is_null() {
                assert_eq!(receipt["status"], "0x1", "reverted in {hash}");
                println!("{hash}: {} gas", number(&receipt["gasUsed"]));
                return;
            }
            std::thread::sleep(Duration::from_millis(50));
        }
        panic!("no receipt for {hash}");
    }
}

impl Chain for Fork {
    fn ask(&mut self, body: &[u8]) -> Result<Vec<u8>, String> {
        let said = |e: std::io::Error| e.to_string();
        let mut stream = TcpStream::connect(self.at).map_err(said)?;
        stream.set_read_timeout(Some(Duration::from_secs(120))).map_err(said)?;
        let head = format!(
            "POST / HTTP/1.1\r\nHost: {}\r\nContent-Type: application/json\r\n\
             Content-Length: {}\r\nConnection: close\r\n\r\n",
            self.at,
            body.len()
        );
        stream.write_all(head.as_bytes()).and_then(|()| stream.write_all(body)).map_err(said)?;
        let mut reply = Vec::new();
        stream.read_to_end(&mut reply).map_err(said)?;
        let end = reply.windows(4).position(|w| w == b"\r\n\r\n").ok_or("no HTTP answer")?;
        let head = String::from_utf8_lossy(&reply[..end]).to_ascii_lowercase();
        if !head.starts_with("http/1.1 200") || head.contains("transfer-encoding") {
            return Err(head);
        }
        Ok(reply.split_off(end + 4))
    }
}
