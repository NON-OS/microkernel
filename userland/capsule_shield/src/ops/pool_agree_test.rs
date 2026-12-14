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

//! Two answers to one request held to each other, by what it asks.

use nonos_eth_rpc::{request_block_number, request_chain_id, request_code, request_logs};
use nonos_eth_rpc::{request_eth_call, request_nonce};

use super::{agreed, SPLIT};

fn reply(result: &str) -> Vec<u8> {
    format!("{{\"jsonrpc\":\"2.0\",\"id\":1,\"result\":{result}}}").into_bytes()
}

fn log(data: &str, tx: &str) -> String {
    format!(
        "[{{\"address\":\"0x{}\",\"topics\":[\"0x{}\"],\"data\":\"0x{data}\",         \"blockNumber\":\"0x10\",\"transactionHash\":\"0x{tx}\",\"removed\":false}}]",
        "70".repeat(20),
        "ab".repeat(32)
    )
}

#[test]
fn the_head_is_the_lower_of_the_two() {
    let body = request_block_number(1);
    let (low, high) = (reply("\"0x10\""), reply("\"0x11\""));
    assert_eq!(agreed(&body, high.clone(), &low), Ok(low.clone()));
    assert_eq!(agreed(&body, low.clone(), &high), Ok(low.clone()));
    assert_eq!(agreed(&body, low, &reply("null")), Err(String::from(SPLIT)));
}

#[test]
fn a_page_of_logs_is_the_same_logs_at_both_or_refused() {
    let body = request_logs(&[0x70; 20], &[0xab; 32], 1, 2, 1);
    let one = reply(&log("01", &"11".repeat(32)));
    let spaced = reply(&log("01", &"11".repeat(32)).replace(',', ", "));
    assert_eq!(agreed(&body, one.clone(), &spaced), Ok(one.clone()));
    let other_data = reply(&log("02", &"11".repeat(32)));
    let other_tx = reply(&log("01", &"22".repeat(32)));
    for other in [other_data, other_tx, reply("[]"), reply("\"0x\"")] {
        assert_eq!(agreed(&body, one.clone(), &other), Err(String::from(SPLIT)));
    }
}

#[test]
fn a_call_a_code_a_chain_and_a_nonce_are_one_value_at_both() {
    let call = request_eth_call(&[0x70; 20], &[1, 2, 3, 4], 1);
    let word = reply(&format!("\"0x{}\"", "ab".repeat(32)));
    let upper = reply(&format!("\"0x{}\"", "AB".repeat(32)));
    let other = reply(&format!("\"0x{}\"", "ac".repeat(32)));
    assert_eq!(agreed(&call, word.clone(), &upper), Ok(word.clone()));
    assert_eq!(agreed(&call, word.clone(), &other), Err(String::from(SPLIT)));
    let code = request_code(&[0x70; 20], 1);
    assert_eq!(agreed(&code, reply("\"0x6000\""), &reply("\"0x6001\"")), Err(String::from(SPLIT)));
    let chain = request_chain_id(1);
    assert_eq!(agreed(&chain, reply("\"0x1\""), &reply("\"0x01\"")), Ok(reply("\"0x1\"")));
    assert_eq!(agreed(&chain, reply("\"0x1\""), &reply("\"0xaa36a7\"")), Err(String::from(SPLIT)));
    let nonce = request_nonce(&[0x5e; 20], 1);
    assert_eq!(agreed(&nonce, reply("\"0x7\""), &reply("\"0x8\"")), Err(String::from(SPLIT)));
    let error = br#"{"jsonrpc":"2.0","id":1,"error":{"code":-32000}}"#;
    assert_eq!(agreed(&call, word, error), Err(String::from(SPLIT)));
}
