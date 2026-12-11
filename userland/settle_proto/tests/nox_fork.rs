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

//! Every read the OS makes of $NOX through settle, against the live mainnet
//! token at the latest block: each NOX view in the table, and D11
//! noxVersion(), implementation slot and code. Runs only when NOX_FORK_RPC
//! names a mainnet RPC endpoint, as the nox/vyper fork tests do; it asks that
//! endpoint with the `curl` binary. A read that reverts, or an answer D11
//! would refuse, fails it.

use std::io::Write;
use std::process::{Command, Stdio};

use nonos_eth_rpc::{hex_bytes, object_for_id, request_batch, request_code, request_eth_call};
use nonos_eth_rpc::{request_storage, string_field};
use nonos_nox_config::{address, nox_final_code_matches, nox_version_matches, Contract, MAINNET};
use nonos_nox_config::{IMPLEMENTATION_SLOT, NOX_FINAL_IMPLEMENTATION};
use nonos_settle_proto::{view_calldata, Arg, VIEWS};
use sha3::{Digest, Keccak256};

fn endpoint() -> Option<String> {
    std::env::var("NOX_FORK_RPC").ok().filter(|u| !u.is_empty())
}

fn post(url: &str, body: &[u8]) -> Vec<u8> {
    let mut child = Command::new("curl")
        .args(["--silent", "--show-error", "--fail", "--max-time", "60"])
        .args(["-H", "Content-Type: application/json", "--data-binary", "@-", url])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .expect("curl");
    child.stdin.take().expect("stdin").write_all(body).expect("the request");
    let out = child.wait_with_output().expect("curl ran");
    assert!(out.status.success(), "the RPC refused the request");
    out.stdout
}

/* Answer `id` result bytes, or a panic naming what the node said. */
fn result(resp: &[u8], id: u64, what: &str) -> Vec<u8> {
    let obj = object_for_id(resp, id).unwrap_or_else(|| panic!("{what}: no answer"));
    let said = || String::from_utf8_lossy(obj).into_owned();
    let text = string_field(obj, b"result").unwrap_or_else(|| panic!("{what}: {}", said()));
    hex_bytes(text).unwrap_or_else(|| panic!("{what}: {}", said()))
}

/* A word of `arg` form: an address is the token. */
fn arg_word(arg: Arg, nox: &[u8; 20]) -> [u8; 32] {
    let mut w = [0u8; 32];
    match arg {
        Arg::Address => w[12..].copy_from_slice(nox),
        Arg::Bool | Arg::U8 | Arg::U64 => w[31] = 1,
        Arg::Word => w[31] = 7,
    }
    w
}

#[test]
fn every_nox_view_and_d11_answers_on_the_live_token() {
    let Some(url) = endpoint() else {
        eprintln!("NOX_FORK_RPC not set: the NOX fork test is skipped");
        return;
    };
    let nox = address(MAINNET, Contract::NoxToken).unwrap();
    let views: Vec<_> = VIEWS.iter().filter(|v| v.contract == Contract::NoxToken).collect();
    assert!(views.iter().any(|v| v.signature == "noxVersion()"), "D11 reads it from the table");
    let asks: Vec<Vec<u8>> = views
        .iter()
        .zip(1u64..)
        .map(|(v, id)| {
            let args: Vec<[u8; 32]> = v.args.iter().map(|a| arg_word(*a, &nox)).collect();
            request_eth_call(&nox, &view_calldata(v, &args).unwrap(), id)
        })
        .collect();
    let refs: Vec<&[u8]> = asks.iter().map(Vec::as_slice).collect();
    let resp = post(&url, &request_batch(&refs));
    for (v, id) in views.iter().zip(1u64..) {
        let ret = result(&resp, id, v.signature);
        assert!(!ret.is_empty() && ret.len().is_multiple_of(32), "view {} {}", v.id, v.signature);
        if v.signature == "noxVersion()" {
            assert!(nox_version_matches(&ret), "noxVersion() is not NONOS_NOX_FINAL");
        }
        eprintln!("view {} {} answered {} bytes", v.id, v.signature, ret.len());
    }

    let slot = result(&post(&url, &request_storage(&nox, &IMPLEMENTATION_SLOT, 1)), 1, "slot");
    assert_eq!(slot.len(), 32);
    assert_eq!(slot[..12], [0u8; 12]);
    let implementation: [u8; 20] = slot[12..].try_into().unwrap();
    assert_eq!(implementation, NOX_FINAL_IMPLEMENTATION, "the proxy names another implementation");
    let mut code = result(&post(&url, &request_code(&implementation, 1)), 1, "code");
    let hashed = |c: &[u8]| -> [u8; 32] { Keccak256::digest(c).into() };
    assert!(nox_final_code_matches(&mut code, &implementation, hashed), "not the pinned code");
    eprintln!("D11: implementation and its {} bytes of code match the pin", code.len());
}
