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

//! The meter bytes against NoxWorkSettlement. This test builds the
//! approve, open and settle calldata the meter sends for one channel on the
//! local devnet (chain 31337), with the voucher signed by the keyring
//! signer and v biased by 27 as op 30 returns it. It holds them equal to
//! tests/fixtures/meter_devnet.txt, the calldata nox/vyper/tools/devnet.py
//! sent to the Vyper NoxWorkSettlement on that devnet, an anvil fork of
//! mainnet: the channel opened with the deposit and settled the voucher.

mod host;

use host::{keccak, Host};
use nonos_nox_config::{domain_words_at, SETTLEMENT, UNIT_SECOND};
use nonos_nox_meter::open::{approve_data, open_data};
use nonos_nox_meter::settle::settle_data;
use nonos_nox_meter::voucher::{ChannelKey, Voucher};
use nonos_secp256k1::{public_key_from_secret, sign};

const FIXTURE: &str = include_str!("fixtures/meter_devnet.txt");
const DEVNET: u64 = 31_337;
/// Where the local deployment puts NoxWorkSettlement: the fifth contract
/// of the first local account (openings, verifier, quote check, bond,
/// settlement), as nox/vyper/tools/deploy_plan.py orders them.
const SETTLEMENT_AT: [u8; 20] = addr("dc64a140aa3e981100a9beca4e685f962f0cf6c9");
const NOX: [u8; 20] = addr("0a26c80be4e060e688d7c23addb92cbb5d2c9eca");
const PAYEE: [u8; 20] = [0xbb; 20];
const LISTING: [u8; 32] = [2; 32];
const DEPOSIT: u128 = 100_000_000_000_000_000_000;
const CUMULATIVE: u128 = 7_000_000_000_000_000_000;
const EXPIRY: u64 = 1_799_000_000;

const fn addr(s: &str) -> [u8; 20] {
    let b = s.as_bytes();
    let mut out = [0u8; 20];
    let mut i = 0;
    while i < 20 {
        out[i] = nibble(b[2 * i]) << 4 | nibble(b[2 * i + 1]);
        i += 1;
    }
    out
}

const fn nibble(c: u8) -> u8 {
    match c {
        b'0'..=b'9' => c - b'0',
        _ => c - b'a' + 10,
    }
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

/// The key of the meter for this test and its address.
fn payer() -> ([u8; 32], [u8; 20]) {
    let sk = keccak(b"nonos meter devnet test key");
    let pk = public_key_from_secret(&sk).unwrap();
    let mut a = [0u8; 20];
    a.copy_from_slice(&keccak(&pk[1..])[12..]);
    (sk, a)
}

fn calls() -> [Vec<u8>; 3] {
    let (sk, payer) = payer();
    let key = ChannelKey {
        chain_id: DEVNET,
        settlement: SETTLEMENT_AT,
        payer,
        payee: PAYEE,
        listing_id: LISTING,
        open_nonce: 0,
    };
    let v = Voucher {
        channel_id: key.id(&Host),
        payer,
        payee: PAYEE,
        listing_id: LISTING,
        unit: UNIT_SECOND,
        cumulative: CUMULATIVE,
        seq: 1,
        expiry: EXPIRY,
        usage_root: [0; 32],
    };
    let domain = keccak(&domain_words_at(&SETTLEMENT, DEVNET, SETTLEMENT_AT));
    let digest = keccak(&[&[0x19, 0x01][..], &domain, &v.struct_hash(&Host)].concat());
    let mut sig = sign(&sk, &digest).unwrap().to_bytes();
    sig[64] += 27;
    [
        approve_data(&SETTLEMENT_AT, DEPOSIT).to_vec(),
        open_data(&PAYEE, &LISTING, DEPOSIT, EXPIRY, &payer).to_vec(),
        settle_data(&[(v, sig)]),
    ]
}

#[test]
fn the_fixture_is_the_meters_own_calldata() {
    let (_, payer) = payer();
    let [approve, open, settle] = calls();
    let want = format!(
        "payer {}\nnox {}\napprove {}\nopen {}\nsettle {}\n",
        hex(&payer),
        hex(&NOX),
        hex(&approve),
        hex(&open),
        hex(&settle)
    );
    assert_eq!(FIXTURE, want, "regenerate the fixture from this output:\n{want}");
}
