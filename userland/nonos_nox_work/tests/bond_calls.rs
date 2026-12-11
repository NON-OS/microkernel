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
//! The calls to the Vyper machine bond, for fixed inputs, held equal to
//! tests/fixtures/bond_calls.txt. nox/vyper/tests/test_bond_calls.py encodes
//! the same inputs with the compiled Vyper ABI and holds them to the same
//! file, so the OS and the deployed bond cannot drift apart.

use nonos_nox_work::{bond_reattest, bond_register, BondPosture, BondReattest, BondRegistration};

const FIXTURE: &str = include_str!("fixtures/bond_calls.txt");

fn hex(b: &[u8]) -> String {
    b.iter().map(|x| format!("{x:02x}")).collect()
}

fn posture() -> BondPosture {
    BondPosture {
        registry_root: [0x5a; 32],
        release_set: [0x5b; 32],
        dma_vendor: 2,
        dma_enforcing: true,
        unconfined_grants: 0,
        identity_devices: 0,
    }
}

#[test]
fn the_bond_calls_are_the_fixtures() {
    let r = BondRegistration {
        ek_hash: [0x77; 32],
        ak_x: [0x88; 32],
        ak_y: [0x99; 32],
        operator: [0x11; 20],
        owner: [0x22; 20],
        image: [0x33; 32],
        anchor_id: [0x44; 32],
        ref_block: 21_000_123,
    };
    let quote = [0xc0u8; 145];
    let lines = [
        (
            "register",
            bond_register(
                &r,
                &posture(),
                &quote,
                (&[0x12; 32], &[0x34; 32]),
                &[[0xab; 32], [0xcd; 32]],
                1_000_000_000_000_000_000_000,
            ),
        ),
        (
            "reattest",
            bond_reattest(
                &BondReattest {
                    machine_id: [0x55; 32],
                    image: [0x66; 32],
                    anchor_id: [0x00; 32],
                    ref_block: 21_000_456,
                },
                &posture(),
                &quote,
                (&[0x12; 32], &[0x34; 32]),
            ),
        ),
    ];
    let want: String = lines.iter().map(|(n, b)| format!("{n} {}\n", hex(b))).collect();
    assert_eq!(FIXTURE, want, "regenerate the fixture from this output:\n{want}");
}
