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
use super::{hosts, refused};

#[test]
fn the_pool_is_read_on_mainnet_alone() {
    let mainnet = hosts(1).expect("the hosts of mainnet");
    assert!(mainnet.len() > 1, "each answer is held to a second host");
    assert!(mainnet.iter().all(|h| !h.contains("sepolia") && !h.ends_with(".onion")));
    assert!(hosts(nonos_nox_config::SEPOLIA).is_none());
}

#[test]
fn an_error_alone_is_a_refusal_and_any_result_is_an_answer() {
    let range =
        br#"{"jsonrpc":"2.0","id":1,"error":{"code":-32600,"message":"up to a 10 block range"}}"#;
    assert!(refused(range));
    assert!(!refused(br#"{"jsonrpc":"2.0","id":1,"result":[]}"#));
    assert!(!refused(br#"[{"id":1,"result":"0x1"},{"id":2,"error":{"code":3}}]"#));
    assert!(!refused(b""));
}
