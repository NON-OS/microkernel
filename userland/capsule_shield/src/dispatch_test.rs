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

//! What a build serves: the depth 26 pool in each, and the older pool on
//! Sepolia in a development build alone.

use shield_wire::*;

use super::{dispatch, of_the_older_pool, NOT_IN_A_RELEASE};

/// Every op of the older pool, by its number.
const OLDER: [u16; 16] = [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 17, 18, 27];
/// Every other op: the shared three, then those of the depth 26 pool.
const SERVED: [u16; 13] = [14, 15, 16, 19, 20, 21, 22, 23, 24, 25, 26, 28, 29];

#[test]
fn each_op_belongs_to_one_pool() {
    for op in 1..=29 {
        assert_eq!(of_the_older_pool(op), OLDER.contains(&op), "op {op}");
        assert_eq!(OLDER.contains(&op), !SERVED.contains(&op), "op {op}");
    }
    assert_eq!(OP_POOL_CLAIM, 29, "the last op, so the loop sees each");
    assert_eq!(dispatch(0, "").0, STATUS_MALFORMED);
    assert_eq!(dispatch(30, "").0, STATUS_MALFORMED);
}

/// Refused before anything is read or started, however it is asked.
#[cfg(not(feature = "devnet"))]
#[test]
fn a_release_refuses_each_op_of_the_older_pool() {
    let _gate = crate::ops::GATE.lock().unwrap_or_else(|e| e.into_inner());
    for op in OLDER {
        for body in ["", FRESH_ONCE, FRESH_HANDED, FRESH_BATCH, "review\n0x00\n1", "ETH\n1\n0"] {
            let (status, said) = dispatch(op, body);
            assert_eq!(status, STATUS_REFUSED, "op {op}");
            assert_eq!(field(&said, "why"), Some(NOT_IN_A_RELEASE), "op {op}");
        }
        assert_eq!(crate::jobs::running(), None, "op {op} started nothing");
    }
}

#[cfg(feature = "devnet")]
#[test]
fn a_development_build_still_serves_them() {
    let _gate = crate::ops::GATE.lock().unwrap_or_else(|e| e.into_inner());
    let (status, said) = dispatch(OP_STATE, "");
    assert_eq!((status, field(&said, "unlocked")), (STATUS_OK, Some("0")));
    let (_, said) = dispatch(OP_FRESH_ADDRESS, FRESH_HANDED);
    assert_ne!(field(&said, "why"), Some(NOT_IN_A_RELEASE));
}

/// The depth 26 pool answers through the same door in every build.
#[test]
fn every_build_opens_the_mainnet_pool() {
    let _gate = crate::ops::GATE.lock().unwrap_or_else(|e| e.into_inner());
    let pin = nonos_nox_config::MAINNET_SHIELD_POOL;
    let words = "abandon abandon abandon abandon abandon abandon abandon abandon abandon \
                 abandon abandon about";
    let ask = ["1".to_string(), hex(&pin.address), pin.block.to_string(), words.to_string()];
    let (status, said) = dispatch(OP_POOL_OPEN, &ask.join("\n"));
    assert_eq!((status, field(&said, "open")), (STATUS_OK, Some("1")), "{said}");
    let (status, said) = dispatch(OP_POOL_STATE, "");
    assert_eq!((status, field(&said, "chain")), (STATUS_OK, Some("1")));
    assert_eq!(dispatch(OP_LOCK, "").0, STATUS_OK);
    assert_eq!(field(&dispatch(OP_POOL_STATE, "").1, "open"), Some("0"));
}

#[test]
fn the_first_request_builds_the_prover_pool_and_start_does_not() {
    let _ = dispatch(0, "");
    assert!(crate::pool::built());
    assert!(crate::pool::ready() >= 1);
    let main = include_str!("main.rs");
    assert!(!main.contains("pool::"), "the pool is built at start again");
}
