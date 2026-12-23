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

//! The review code gate: a transaction to the NOX token is drafted, and so
//! sent, only when the batch answer shows the proxy slot naming the pinned
//! implementation and that implementation holding the pinned code. Every
//! other answer makes no draft and puts nothing on the wire.

use super::review_gate_fixture::*;
use crate::mounts_market::review_gate::{gate_reads, gated, UNRECOGNISED};
use nonos_nox_config::*;

#[test]
fn the_review_reads_the_proxy_slot_and_the_implementation_code() {
    let reads = gate_reads(MAINNET_ID, &nox());
    assert_eq!(reads.len(), 3);
    let slot = String::from_utf8(reads[0].clone()).unwrap();
    assert!(slot.contains("eth_getStorageAt") && slot.contains(&hex(&nox())[2..]));
    assert!(slot.contains(&hex(&IMPLEMENTATION_SLOT)[2..]));
    let code = String::from_utf8(reads[1].clone()).unwrap();
    assert!(code.contains("eth_getCode") && code.contains(&hex(&NOX_FINAL_IMPLEMENTATION)[2..]));
    let version = String::from_utf8(reads[2].clone()).unwrap();
    assert!(version.contains("eth_call") && version.contains("0x9d7b52c2"));
    assert!(version.contains(&hex(&nox())[2..]));
    assert!(gate_reads(MAINNET_ID, &[0x42; 20]).is_empty());
}

#[test]
fn the_pinned_code_drafts_and_sends_once() {
    let code = final_like(&NOX_FINAL_IMPLEMENTATION);
    let (r, wire) =
        review_then_send(&batch(Some(&slot_of(&NOX_FINAL_IMPLEMENTATION)), Some(&code)));
    assert_eq!(r, Ok(()));
    assert_eq!(wire.len(), 1);
}

#[test]
fn a_code_mismatch_sends_nothing_to_the_rpc() {
    let mut code = final_like(&NOX_FINAL_IMPLEMENTATION);
    code[100] ^= 1;
    let (r, wire) =
        review_then_send(&batch(Some(&slot_of(&NOX_FINAL_IMPLEMENTATION)), Some(&code)));
    assert_eq!(r, Err(UNRECOGNISED));
    assert!(wire.is_empty());
    assert_eq!(UNRECOGNISED, "Token contract not recognised, nothing sent.");
}

#[test]
fn an_upgraded_proxy_sends_nothing_to_the_rpc() {
    let other = [0x11; 20];
    let code = final_like(&other);
    let (r, wire) = review_then_send(&batch(Some(&slot_of(&other)), Some(&code)));
    assert_eq!(r, Err(UNRECOGNISED));
    assert!(wire.is_empty());
}

#[test]
fn a_missing_or_failed_read_sends_nothing_to_the_rpc() {
    let good_slot = slot_of(&NOX_FINAL_IMPLEMENTATION);
    let code = final_like(&NOX_FINAL_IMPLEMENTATION);
    for resp in [
        batch_with_version(Some(&good_slot), Some(&code), None),
        batch_with_version(Some(&good_slot), Some(&code), Some(&[0; 96])),
        batch(None, Some(&code)),
        batch(Some(&good_slot), None),
        batch(Some(&good_slot), Some(&[])),
        batch(Some(&good_slot[1..]), Some(&code)),
        br#"[{"jsonrpc":"2.0","id":8,"error":{"code":-32000,"message":"x"}}]"#.to_vec(),
    ] {
        let (r, wire) = review_then_send(&resp);
        assert_eq!(r, Err(UNRECOGNISED));
        assert!(wire.is_empty());
    }
}

#[test]
fn a_transfer_to_an_address_with_no_pin_needs_no_read() {
    let mut ran = false;
    let r = gated(MAINNET_ID, &[0x42; 20], b"[]", kec, || {
        ran = true;
        Ok(())
    });
    assert_eq!(r, Ok(()));
    assert!(ran);
}

#[test]
fn configured_addresses_without_code_pins_never_open_a_draft() {
    let chain = 11_155_111;
    /* The older pool is named in dev builds alone. */
    let pool = [Contract::ShieldPool, Contract::AmountPolicy].map(|c| address(chain, c));
    assert!(pool.iter().all(|a| a.is_ok() == cfg!(feature = "dev-chain")), "{pool:?}");
    let token = address(chain, Contract::NoxToken).unwrap();
    for to in pool.into_iter().flatten().chain([token]) {
        assert!(gate_reads(chain, &to).is_empty());
        let mut drafted = false;
        let result = gated(chain, &to, b"[]", kec, || {
            drafted = true;
            Ok(())
        });
        assert_eq!(result, Err(UNRECOGNISED));
        assert!(!drafted);
    }
}
