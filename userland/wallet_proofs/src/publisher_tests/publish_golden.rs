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
//! The publish calldata the wallet builds on the work market, pinned in
//! nox/vyper/tests/fixtures/wallet_publish.json, which
//! test_fork_wallet_publish.py sends to NoxListingRegistry on a mainnet
//! fork from the operator of the machine it registers. The machine id is
//! derived as NoxMachineBond derives it, from the first endorsement key
//! hash of the fork kit, keccak256("fork-ek0"); the operator is the address
//! of its first operator key. Run with NOX_WALLET_PUBLISH_WRITE set to
//! write the file instead of comparing it.

use std::path::PathBuf;

use nonos_marketplace_abi::{bond_id, Keccak, MarketplaceEntry, SettleMode};
use nonos_nox_config::{Contract, MACHINE_TAG};
use nonos_settle_proto::KINDS;

use super::fixture::{entry, K};
use super::intents_machine::machine_of;
use crate::intent::{encode, hex, listing_of, publish_of, Machine, Publisher};

/// The address of the private key keccak256("fork-op0") of the fork kit.
const OPERATOR: [u8; 20] = [
    0xc4, 0x4b, 0x09, 0xd9, 0x2c, 0x0a, 0xb8, 0x2c, 0x9c, 0x47, 0xd3, 0xfc, 0xc4, 0x24, 0x72, 0xa1,
    0xc4, 0x93, 0xb7, 0x15,
];
const URI: &str = "https://example.org/r/qwen-small@2";

fn machine_id() -> [u8; 32] {
    K.keccak256(&[MACHINE_TAG, K.keccak256(b"fork-ek0")].concat())
}

/// The fixture entry, sold through the account of the operator.
fn operators_entry() -> MarketplaceEntry {
    let mut e = entry(SettleMode::Escrow);
    let c = e.commerce.as_mut().unwrap();
    c.payee = OPERATOR;
    c.bond_id = bond_id(&K, &OPERATOR, &e.publisher_pubkey);
    e
}

fn fixture_path() -> PathBuf {
    let here = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    here.join("../../nox/vyper/tests/fixtures/wallet_publish.json")
}

fn json(rows: &[(&str, String)]) -> String {
    let body: Vec<String> = rows.iter().map(|(k, v)| format!("  \"{k}\": \"{v}\"")).collect();
    format!("{{\n{}\n}}\n", body.join(",\n"))
}

#[test]
fn the_work_market_publish_matches_the_fork_fixture() {
    let words = machine_of(&OPERATOR, 1);
    let m = Machine { id: Some(machine_id()), words: Some(&words) };
    let e = operators_entry();
    let calls = publish_of(&K, &e, &OPERATOR, 1, URI, Some(&m)).unwrap();
    let [call @ Publisher::Publish {
        publisher_key,
        app_id_hash,
        release_id,
        release_hash,
        bond_id,
        uri,
    }] = calls.as_slice()
    else {
        panic!("{calls:?}")
    };
    assert_eq!(*bond_id, machine_id());
    let kind = KINDS.iter().find(|k| k.id == call.kind()).unwrap();
    assert_eq!(kind.contract, Contract::ListingRegistry);
    let data = encode(call, |_| None).unwrap();
    let rows = [
        ("to", "NoxListingRegistry".to_string()),
        ("from", hex(&OPERATOR)),
        ("calldata", hex(&data)),
        ("machine_id", hex(bond_id)),
        ("publisher_key", hex(publisher_key)),
        ("app_id_hash", hex(app_id_hash)),
        ("listing_id", hex(&listing_of(&K, publisher_key, app_id_hash))),
        ("release_id", hex(release_id)),
        ("release_hash", hex(release_hash)),
        ("uri", String::from_utf8(uri.clone()).unwrap()),
    ];
    let text = json(&rows);
    let path = fixture_path();
    if std::env::var_os("NOX_WALLET_PUBLISH_WRITE").is_some() {
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(&path, &text).unwrap();
    }
    let pinned = std::fs::read_to_string(&path).unwrap_or_default();
    assert_eq!(pinned, text, "{} differs; NOX_WALLET_PUBLISH_WRITE=1 rewrites it", path.display());
}
