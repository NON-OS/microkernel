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

//! Every id and call version 1.2 adds, for fixed inputs, held equal to
//! tests/fixtures/v12_calls.txt; nox/package/contracts V12Parity test
//! holds the contracts' Ids and abi.encodeCall to the same file.

mod host;

use host::Host;
use nonos_nox_work::v12_calls::{self as c, Windows};
use nonos_nox_work::{anchor_id, proof_bounty_id, proof_commit};

const FIXTURE: &str = include_str!("fixtures/v12_calls.txt");
const DEVNET: u64 = 31_337;
const REGISTRY: [u8; 20] = [0xcf; 20];
const BOUNTIES: [u8; 20] = [0xdc; 20];
const WHO: [u8; 20] = [0xbb; 20];
const MACHINE: [u8; 32] = [0x44; 32];

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

#[test]
fn every_v12_id_and_call_is_the_contracts() {
    let anchor = anchor_id(&Host, (DEVNET, &REGISTRY), &WHO, (&[0x11; 32], &[0x22; 32]));
    let bounty = proof_bounty_id(&Host, (DEVNET, &BOUNTIES), &WHO, 3);
    let commitment = proof_commit(&Host, &bounty, &MACHINE, (&[0x55; 32], &[0x66; 32]));
    let w = Windows { commit_end: 1_900_000_000, reveal_end: 1_900_172_800 };
    let reward = 400_000_000_000_000_000_000;
    let lines = [
        ("anchor_id", anchor.to_vec()),
        ("proof_bounty_id", bounty.to_vec()),
        ("proof_commit", commitment.to_vec()),
        ("warm", c::one(c::WARM, &MACHINE)),
        ("appeal", c::one(c::APPEAL, &[0x77; 32])),
        ("finalize", c::one(c::FINALIZE, &[0x77; 32])),
        ("judge", c::one(c::JUDGE, &bounty)),
        ("withdraw_credit", c::withdraw_credit(&[0x88; 20])),
        ("post", c::post(false, &[0x99; 32], reward, &w)),
        ("post_sealed", c::post(true, &[0x99; 32], reward, &w)),
        ("commit", c::commit(&bounty, &MACHINE, &commitment)),
        ("reveal", c::reveal(&bounty, &MACHINE, &[0x55; 32], &[0x66; 32])),
        ("publish", c::publish(&[0x11; 32], &[0x22; 32], &[0x33; 32])),
        ("attest", c::attest(&anchor, &MACHINE, &[0x33; 32])),
        ("challenge", c::challenge(&anchor, &[0x34; 32])),
        ("release_lock", c::release_lock(&anchor, &MACHINE)),
    ];
    let want: String = lines.iter().map(|(n, b)| format!("{n} {}\n", hex(b))).collect();
    assert_eq!(FIXTURE, want, "regenerate the fixture from this output:\n{want}");
}
