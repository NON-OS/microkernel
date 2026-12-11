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

//! A withdrawal settled through EntryPoint v0.7 `handleOps`: the record of
//! the operation whose record the Transfer log names, from its signature.

#[path = "common/ops_encode.rs"]
mod ops_encode;

use ops_encode::{handle_ops, op_signature};
use shield_pool_chain::{settled, Event, Log, Refused, TRANSFER_TOPIC};
use shielded_pool_core::scan::Settled;
use stark8::keccak::keccak256;

fn record(seed: u8) -> Vec<u8> {
    (0..1506u32).map(|i| (i as u8).wrapping_mul(seed)).collect()
}

fn transfer_log(record: &[u8]) -> Log {
    let mut index = [0u8; 32];
    index[31] = 4;
    Log {
        topics: vec![keccak256(TRANSFER_TOPIC.as_bytes()), index],
        data: keccak256(record).to_vec(),
    }
}

#[test]
fn a_withdrawal_reads_as_the_settled_record() {
    let r = record(3);
    let input = handle_ops(&[op_signature(&r, &[5, 1])]);
    let want = Settled { record: r.clone(), idx: vec![5, 1] };
    assert_eq!(settled(&transfer_log(&r), &input), Ok(Event::Settled(want)));
}

#[test]
fn the_operation_whose_record_is_logged_is_read_from_a_bundle() {
    let (a, b) = (record(3), record(7));
    let input = handle_ops(&[op_signature(&a, &[1]), op_signature(&b, &[2, 3])]);
    let Ok(Event::Settled(read)) = settled(&transfer_log(&b), &input) else { panic!("refused") };
    assert_eq!((read.record, read.idx), (b, vec![2, 3]));
}

#[test]
fn a_bundle_without_the_logged_record_is_refused() {
    let (a, b) = (record(3), record(7));
    let input = handle_ops(&[op_signature(&a, &[1])]);
    assert_eq!(settled(&transfer_log(&b), &input), Err(Refused::HashDiffers));
    assert_eq!(settled(&transfer_log(&b), &handle_ops(&[])), Err(Refused::HashDiffers));
}

#[test]
fn a_malformed_operation_or_signature_is_refused() {
    let r = record(3);
    let mut cut = op_signature(&r, &[1]);
    cut.truncate(100);
    assert_eq!(settled(&transfer_log(&r), &handle_ops(&[cut])), Err(Refused::Malformed));
    let input = handle_ops(&[op_signature(&r, &[1])]);
    let mut far = input.clone();
    far[4 + 3 * 32 + 30] = 0xff;
    assert_eq!(settled(&transfer_log(&r), &far), Err(Refused::Malformed));
    assert_eq!(settled(&transfer_log(&r), &input[..200]), Err(Refused::Malformed));
}
