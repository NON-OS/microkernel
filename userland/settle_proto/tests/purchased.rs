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

//! PURCHASED: the settlement Purchased event, read strictly from the log a
//! buy against the Vyper NoxWorkSettlement really emitted on the local
//! devnet, recorded by nox/vyper/tools/devnet.py (the Purchased log in
//! nonos_nox_receipt src/tests/fixtures/devnet_buy.json).

use nonos_eth_rpc::Log;
use nonos_settle_proto::{callers, Purchased, OP_PURCHASED, PURCHASED, PURCHASED_TOPIC};
use sha3::{Digest, Keccak256};

fn h(s: &str) -> [u8; 32] {
    let mut out = [0u8; 32];
    for (i, b) in out.iter_mut().enumerate() {
        *b = u8::from_str_radix(&s[2 * i..2 * i + 2], 16).unwrap();
    }
    out
}

fn devnet_log() -> (Vec<[u8; 32]>, Vec<u8>) {
    let topics = vec![
        PURCHASED_TOPIC,
        h("6e685f57ecfc59cffedab8f41241e1bb0dc78001c162644009bb5e1274ba6d28"),
        h("89182603973267f1a52924256082c0fd550ec0ecc6182f2bc612607244851319"),
        h("0000000000000000000000003c44cdddb6a900fa2b585dd299e03d12fa4293bc"),
    ];
    let data =
        [h("0000000000000000000000000000000000000000000000015af1d78b58c40000"), [0; 32]].concat();
    (topics, data)
}

#[test]
fn the_topic_is_the_events_signature() {
    assert_eq!(PURCHASED_TOPIC[..], Keccak256::digest(PURCHASED.as_bytes())[..]);
}

#[test]
fn the_devnet_buy_reads_as_a_paid_install() {
    let (t, d) = devnet_log();
    let p = Purchased::from_log(&t, &d).unwrap();
    assert_eq!(p.price, 25_000_000_000_000_000_000);
    assert_eq!(p.buyer[..2], [0x3c, 0x44]);
    assert!(!p.escrowed);
    assert_eq!(Purchased::parse(&p.encode()), Some(p));
}

#[test]
fn every_word_is_read_strictly() {
    let (t, d) = devnet_log();
    let mut flag = d.clone();
    flag[63] = 2;
    assert_eq!(Purchased::from_log(&t, &flag), None, "an escrow flag that is no bool");
    let mut buyer = t.clone();
    buyer[3][0] = 1;
    assert_eq!(Purchased::from_log(&buyer, &d), None, "an address word with high bits");
    let mut other = t.clone();
    other[0][0] ^= 1;
    assert_eq!(Purchased::from_log(&other, &d), None, "another event");
    assert_eq!(Purchased::from_log(&t, &d[..32]), None, "a short body");
    assert_eq!(Purchased::from_log(&t[..3], &d), None, "three topics");
    let mut enc = Purchased::from_log(&t, &d).unwrap().encode();
    enc[100] = 2;
    assert_eq!(Purchased::parse(&enc), None);
}

#[test]
fn only_the_settlement_proves_a_paid_install() {
    let (topics, data) = devnet_log();
    let log = |address: [u8; 20]| Log {
        address,
        topics: topics.clone(),
        data: data.clone(),
        block: 1,
        tx: [3; 32],
    };
    let paid = Purchased::from_log(&topics, &data);
    assert_eq!(Purchased::in_receipt(&[log(SETTLEMENT)], &SETTLEMENT), paid);
    assert_eq!(Purchased::in_receipt(&[log([9; 20])], &SETTLEMENT), None, "a look-alike contract");
    assert_eq!(Purchased::in_receipt(&[log([9; 20]), log(SETTLEMENT)], &SETTLEMENT), paid);
    assert_eq!(Purchased::in_receipt(&[], &SETTLEMENT), None, "no event");
}

const SETTLEMENT: [u8; 20] = [0x5e; 20];

#[test]
fn app_store_and_the_installer_may_ask() {
    let names = callers(OP_PURCHASED).unwrap();
    assert!(names.contains(&b"app.store".as_slice()));
    assert!(names.contains(&b"installer".as_slice()));
}
