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

//! Every id and every call this crate builds, for fixed inputs, held equal
//! to tests/fixtures/work_calls.txt. nox/package/contracts WorkParity test
//! holds the contracts' own Ids and abi.encodeCall to the same file, so the
//! OS and the contracts cannot drift apart.

mod host;

use host::Host;
use nonos_nox_config::{STATEMENT_CLAIM, STATEMENT_LISTING, UNIT_INSTALL};
use nonos_nox_work::{buy, buy_escrowed, claim_bounty, list, register, register_bound};
use nonos_nox_work::{Listing, Posture, Registration, Statement};

const FIXTURE: &str = include_str!("fixtures/work_calls.txt");
const DEVNET: u64 = 31_337;
const BOND: [u8; 20] = [0x5f; 20];
const SETTLEMENT: [u8; 20] = [0xe7; 20];

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

fn listing() -> Listing {
    Listing {
        kind: 2,
        price_model: 1,
        unit: UNIT_INSTALL,
        price: 25_000_000_000_000_000_000,
        payout: [0xbb; 20],
        content_hash: [0x11; 32],
        claim_hash: [0x22; 32],
        stake: 100_000_000_000_000_000_000,
        salt: [0x33; 32],
    }
}

fn registration() -> Registration {
    Registration {
        ek_hash: [0x77; 32],
        ak_x: [0x88; 32],
        ak_y: [0x99; 32],
        operator: [0xaa; 20],
        owner: [0xbb; 20],
        release: [0x55; 32],
        ref_block: 26_550_770,
    }
}

fn statement(kind: u8, subject: [u8; 32], body: [u8; 32]) -> Statement {
    let machine_id = registration().machine_id(&Host);
    Statement { machine_id, kind, subject, seq: 0, body, release: [0x55; 32], attestation: 0 }
}

#[test]
fn every_id_and_call_is_the_contracts() {
    let (l, r) = (listing(), registration());
    let sig = [[0x66u8; 64].as_slice(), &[0x1b]].concat().try_into().unwrap();
    let machine = r.machine_id(&Host);
    let id = l.id(&Host, DEVNET, &SETTLEMENT, &machine);
    let body = l.body(&Host);
    let lines = [
        ("machine_id", machine.to_vec()),
        ("enrol_leaf", r.enrol_leaf(&Host).to_vec()),
        ("quote_nonce", r.quote_nonce(&Host, DEVNET, &BOND, &[0xee; 32]).to_vec()),
        ("listing_body", body.to_vec()),
        ("listing_id", id.to_vec()),
        ("list", list(&l, &statement(STATEMENT_LISTING, id, body), &sig)),
        (
            "claim_bounty",
            claim_bounty(&[0x99; 32], &statement(STATEMENT_CLAIM, [0x99; 32], [0x44; 32]), &sig),
        ),
        ("buy", buy(&id, 25_000_000_000_000_000_000)),
        ("buy_escrowed", buy_escrowed(&id, 25_000_000_000_000_000_000)),
        (
            "register",
            register(
                &r,
                &[0xc0; 145],
                (&[0x12; 32], &[0x34; 32]),
                &[[0xab; 32], [0xcd; 32]],
                1_000_000_000_000_000_000_000,
            ),
        ),
        (
            "register_bound",
            register_bound(
                &r,
                &Posture {
                    registry_root: [0x5a; 32],
                    dma_vendor: 1,
                    dma_enforcing: true,
                    unconfined_grants: 0,
                    identity_devices: 3,
                },
                &[0xc0; 145],
                (&[0x12; 32], &[0x34; 32]),
                &[[0xab; 32], [0xcd; 32]],
                1_000_000_000_000_000_000_000,
            ),
        ),
    ];
    let want: String = lines.iter().map(|(n, b)| format!("{n} {}\n", hex(b))).collect();
    assert_eq!(FIXTURE, want, "regenerate the fixture from this output:\n{want}");
}
