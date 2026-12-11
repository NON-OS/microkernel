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

//! A Pay log and its pay call, and a Transfer log and its settle call, read
//! into the events of the core; a call that does not match its log is refused.

mod support;

use shield_pool_chain::{paid, settled, Event, Refused, PAY_TOPIC};
use shielded_pool_core::scan::{Paid, Settled};
use support::*;

#[test]
fn a_pay_log_and_its_call_read_as_the_queued_payment() {
    let p = payment();
    let want = Paid { index: 7, cm: CM, asset: ASSET, payment: p.clone() };
    assert_eq!(paid(&pay_log(7, &p), &pay_input(&p)), Ok(Event::Paid(want)));
}

#[test]
fn a_pay_call_with_a_permit_reads_the_same_payment() {
    let p = payment();
    let mut input = pay_input(&p);
    let sig = "pay(address,uint256,uint256[4],bytes,(uint256,uint8,bytes32,bytes32))";
    input[..4].copy_from_slice(&stark8::keccak::keccak256(sig.as_bytes())[..4]);
    input.splice(4 + 7 * 32..4 + 7 * 32, [0u8; 4 * 32]);
    let offset = (7 + 4) * 32u64;
    input[4 + 6 * 32 + 24..4 + 7 * 32].copy_from_slice(&offset.to_be_bytes());
    let Ok(Event::Paid(read)) = paid(&pay_log(7, &p), &input) else { panic!("refused") };
    assert_eq!(read.payment, p);
}

#[test]
fn a_settle_log_and_its_call_read_as_the_settled_record() {
    let r = record();
    let want = Settled { record: r.clone(), idx: vec![3, 0, 9] };
    assert_eq!(
        settled(&transfer_log(2, &r), &settle_input(&r, &[3, 0, 9])),
        Ok(Event::Settled(want))
    );
}

#[test]
fn a_call_whose_bytes_differ_from_the_log_is_refused() {
    let (p, r) = (payment(), record());
    let mut other = p.clone();
    other[0] ^= 1;
    assert_eq!(paid(&pay_log(7, &p), &pay_input(&other)), Err(Refused::HashDiffers));
    let mut moved = r.clone();
    moved[1505] ^= 1;
    assert_eq!(
        settled(&transfer_log(2, &r), &settle_input(&moved, &[1])),
        Err(Refused::HashDiffers)
    );
}

#[test]
fn another_log_or_another_call_is_refused() {
    let (p, r) = (payment(), record());
    assert_eq!(paid(&transfer_log(7, &r), &pay_input(&p)), Err(Refused::NotTheLog));
    assert_eq!(settled(&pay_log(2, &p), &settle_input(&r, &[1])), Err(Refused::NotTheLog));
    assert_eq!(paid(&pay_log(7, &p), &settle_input(&r, &[1])), Err(Refused::NotTheCall));
    assert_eq!(settled(&transfer_log(2, &r), &pay_input(&p)), Err(Refused::NotTheCall));
    assert_eq!(paid(&pay_log(7, &p), &[0x01, 0x02]), Err(Refused::NotTheCall));
}

#[test]
fn a_log_of_another_shape_is_refused() {
    let p = payment();
    let mut short = pay_log(7, &p);
    short.data.pop();
    assert_eq!(paid(&short, &pay_input(&p)), Err(Refused::Malformed));
    let mut untopiced = pay_log(7, &p);
    untopiced.topics.pop();
    assert_eq!(paid(&untopiced, &pay_input(&p)), Err(Refused::NotTheLog));
    let mut huge = log(PAY_TOPIC, 0, &[CM, stark8::keccak::keccak256(&p)]);
    huge.topics[1][0] = 1;
    assert_eq!(paid(&huge, &pay_input(&p)), Err(Refused::Malformed));
}

#[test]
fn a_call_with_an_offset_or_length_out_of_range_is_refused() {
    let p = payment();
    let input = pay_input(&p);
    let mut far = input.clone();
    far[4 + 6 * 32 + 30] = 0xff;
    assert_eq!(paid(&pay_log(7, &p), &far), Err(Refused::Malformed));
    let mut long = input.clone();
    long[4 + 7 * 32 + 29] = 0xff;
    assert_eq!(paid(&pay_log(7, &p), &long), Err(Refused::Malformed));
    let mut askew = input;
    askew[4 + 6 * 32 + 31] += 1;
    assert_eq!(paid(&pay_log(7, &p), &askew), Err(Refused::Malformed));
    assert_eq!(paid(&pay_log(7, &p), &pay_input(&p)[..300]), Err(Refused::Malformed));
}
