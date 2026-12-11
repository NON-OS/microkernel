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
//! The id a key registers under after zero, one and two not-genuine TPM
//! verdicts, and the quote nonce bound to the second, held equal to
//! tests/fixtures/machine_ids.txt. nox/vyper/tests/test_machine_ids.py reads
//! the same ids from the compiled bond after real slashes and holds them to
//! the same file, so the OS binds a quote to the id the bond will check.

mod host;

use host::Host;
use nonos_nox_work::{machine_id_at, machine_id_read, quote_nonce, verdicts_behind};
use nonos_nox_work::{BondRegistration, MACHINE_ID_OF};

const FIXTURE: &str = include_str!("fixtures/machine_ids.txt");
const EK: [u8; 32] = [0x77; 32];
const DEVNET: u64 = 31_337;
const BOND: [u8; 20] = [0x5f; 20];
const OPERATOR: [u8; 20] = [0xaa; 20];
const REF_BLOCK: u64 = 26_550_770;

fn hex(b: &[u8]) -> String {
    b.iter().map(|x| format!("{x:02x}")).collect()
}

#[test]
fn three_generations_of_one_key_and_a_nonce_are_the_fixture() {
    let id = |n| machine_id_at(&Host, &EK, n);
    let nonce = quote_nonce(DEVNET, &BOND, &id(1), &OPERATOR, REF_BLOCK, &[0xee; 32]);
    let lines = [
        ("machine_id_0", id(0)),
        ("machine_id_1", id(1)),
        ("machine_id_2", id(2)),
        ("quote_nonce_1", nonce),
    ];
    let want: String = lines.iter().map(|(n, b)| format!("{n} {}\n", hex(b))).collect();
    assert_eq!(FIXTURE, want, "regenerate the fixture from this output:\n{want}");
}

#[test]
fn a_registration_binds_its_quote_to_the_id_read_not_the_first() {
    let r = BondRegistration {
        ek_hash: EK,
        ak_x: [0x88; 32],
        ak_y: [0x99; 32],
        operator: OPERATOR,
        owner: [0xbb; 20],
        image: [0x33; 32],
        anchor_id: [0x44; 32],
        ref_block: REF_BLOCK,
    };
    let (first, read) = (machine_id_at(&Host, &EK, 0), machine_id_at(&Host, &EK, 1));
    let at = |id| r.quote_nonce(DEVNET, &BOND, id, &[0xee; 32]);
    assert_eq!(at(&read), quote_nonce(DEVNET, &BOND, &read, &OPERATOR, REF_BLOCK, &[0xee; 32]));
    assert_ne!(at(&read), at(&first), "a quote for the first id is not one for the id read");
}

#[test]
fn the_answer_of_the_view_is_one_word_that_is_not_zero() {
    assert_eq!(MACHINE_ID_OF, 87);
    let id = machine_id_at(&Host, &EK, 3);
    assert_eq!(machine_id_read(&[id]), Some(id));
    assert_eq!(machine_id_read(&[[0; 32]]), None, "zero is no machine");
    assert_eq!(machine_id_read(&[]), None);
    assert_eq!(machine_id_read(&[id, id]), None, "two words are another view");
}

#[test]
fn the_verdicts_behind_an_id_are_found_within_the_bound_only() {
    for n in 0..5 {
        let id = machine_id_at(&Host, &EK, n);
        assert_eq!(verdicts_behind(&Host, &EK, &id, 4), Some(n));
    }
    let far = machine_id_at(&Host, &EK, 5);
    assert_eq!(verdicts_behind(&Host, &EK, &far, 4), None);
    assert_eq!(verdicts_behind(&Host, &[0x78; 32], &far, 8), None, "another key");
}
