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

//! Each step of jury_step.rs, built by step_call, is a call the jury duty
//! signs; another machine, contract, chain, value, gas, fee, selector,
//! padding or header is refused.

mod host;

use host::Host;
use nonos_nox_work::jury_calls as c;
use nonos_nox_work::jury_duty::{duty_allows, Duty, Tx, MAX_HEADER};
use nonos_nox_work::jury_plan::Seed;
use nonos_nox_work::jury_step::{step_call, Step};

const JURY: [u8; 32] = [0x77; 32];
const ME: [u8; 32] = [0x44; 32];
const SALT: [u8; 32] = [0x66; 32];
const DUTY: Duty = Duty {
    chain_id: 1,
    jury: [0x1a; 20],
    machine: ME,
    gas_max: nonos_nox_config::JURY_GAS_MAX,
    max_fee_per_gas: 100,
    max_priority_fee_per_gas: 10,
};

fn tx(data: &[u8]) -> Tx<'_> {
    Tx {
        chain_id: 1,
        to: [0x1a; 20],
        value: 0,
        gas: 1_000_000,
        max_fee_per_gas: 100,
        max_priority_fee_per_gas: 10,
        data,
    }
}

fn calls(machine: &[u8; 32], header: &[u8]) -> Vec<Vec<u8>> {
    let steps = [
        Step::Draw(Seed::Header(9)),
        Step::Draw(Seed::Bare),
        Step::Commit(0),
        Step::Reveal(0),
        Step::Resolve,
        Step::Finalize,
    ];
    let call = |s| step_call(&Host, s, &JURY, machine, Some(header), Some((5, SALT))).unwrap();
    steps.into_iter().map(call).collect()
}

#[test]
fn every_step_is_signed_and_no_wait_sends() {
    let header: Vec<u8> = (0..=255u8).cycle().take(MAX_HEADER).collect();
    for data in calls(&ME, &header) {
        assert!(duty_allows(&DUTY, &tx(&data)), "{:02x?}", &data[..4]);
    }
    for s in [Step::WaitBlock(1), Step::WaitTime(1), Step::Behind, Step::Done] {
        assert_eq!(step_call(&Host, s, &JURY, &ME, None, Some((1, SALT))), None);
    }
    assert_eq!(step_call(&Host, Step::Draw(Seed::Header(9)), &JURY, &ME, None, None), None);
    assert_eq!(step_call(&Host, Step::Commit(0), &JURY, &ME, None, None), None);
    assert_eq!(step_call(&Host, Step::Reveal(0), &JURY, &ME, None, None), None);
}

#[test]
fn another_machine_contract_chain_value_gas_or_fee_is_refused() {
    let data = c::resolve(&JURY);
    let ok = tx(&data);
    let bad = [
        Tx { chain_id: 5, ..ok },
        Tx { to: [0x1b; 20], ..ok },
        Tx { value: 1, ..ok },
        Tx { gas: nonos_nox_config::JURY_GAS_MAX + 1, ..ok },
        Tx { max_fee_per_gas: 101, ..ok },
        Tx { max_priority_fee_per_gas: 11, ..ok },
        Tx { max_fee_per_gas: 5, max_priority_fee_per_gas: 6, ..ok },
    ];
    for t in bad {
        assert!(!duty_allows(&DUTY, &t), "{t:?}");
    }
    for data in calls(&[0x45; 32], b"h").into_iter().skip(2).take(2) {
        assert!(!duty_allows(&DUTY, &tx(&data)), "a vote for another machine");
    }
}

#[test]
fn only_the_calldata_the_os_writes_is_signed() {
    let mut bad: Vec<Vec<u8>> = Vec::new();
    for data in calls(&ME, b"header") {
        let mut longer = data.clone();
        longer.push(0);
        bad.push(longer);
        bad.push(data[..data.len() - 1].to_vec());
        let mut high = data.clone();
        bad.extend(high.get_mut(4 + 32).map(|b| *b ^= 0x80).map(|_| high.clone()));
    }
    let mut padded = c::draw(&JURY, Some(b"header"));
    *padded.last_mut().unwrap() = 1;
    bad.push(padded);
    bad.push(c::draw(&JURY, Some(&[0u8; MAX_HEADER + 1])));
    bad.push(c::commit_vote(&JURY, &ME, &[0; 32]));
    let mut vote = c::reveal_vote(&JURY, &ME, 5, &SALT);
    vote[4 + 64] = 1;
    bad.push(vote);
    bad.push([0xec, 0xe1, 0xde, 0x44].iter().chain(&JURY).copied().collect());
    bad.push([0x6c, 0x8c, 0xc9, 0xd9].iter().chain(&[0; 32]).copied().collect());
    for data in bad.iter().chain([&Vec::new()]) {
        assert!(!duty_allows(&DUTY, &tx(data)), "{:02x?}", data);
    }
}
