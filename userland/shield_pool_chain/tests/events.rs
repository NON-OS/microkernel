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

//! The logs the pool contract emitted for fixed calls
//! (`contracts/test/vectors/events.json` of the pool, copied byte for byte)
//! read into the events of the core, and every other shape refused.

use serde_json::Value;
use shield_pool_chain::{paid, read, settled, Event, Log, Refused};
use shielded_pool_core::scan::{Paid, Settled};

fn hex(text: &str) -> Vec<u8> {
    (0..text.len()).step_by(2).map(|i| u8::from_str_radix(&text[i..i + 2], 16).unwrap()).collect()
}

fn case(name: &str) -> (Log, Value) {
    let all: Value = serde_json::from_str(include_str!("fixtures/events.json")).unwrap();
    let v = all[name].clone();
    let topics = v["topics"].as_array().unwrap().iter();
    let topics = topics.map(|t| hex(t.as_str().unwrap()).try_into().unwrap()).collect();
    (Log { topics, data: hex(v["data"].as_str().unwrap()) }, v)
}

fn field(v: &Value, key: &str) -> Vec<u8> {
    hex(v[key].as_str().unwrap().trim_start_matches("0x"))
}

#[test]
fn each_pay_log_of_the_contract_reads_as_its_queued_payment() {
    for k in 0..3u64 {
        let (log, v) = case(&format!("pay{k}"));
        let want = Paid {
            index: k,
            cm: field(&v, "cm").try_into().unwrap(),
            asset: field(&v, "asset").try_into().unwrap(),
            payment: field(&v, "payment"),
        };
        assert_eq!(want.payment.len(), 1186);
        assert_eq!(paid(&log), Ok(Event::Paid(want.clone())));
        assert_eq!(read(&log), Ok(Event::Paid(want)));
    }
}

#[test]
fn the_transfer_log_of_the_contract_reads_as_its_record_and_indices() {
    let (log, v) = case("transfer");
    let want = Settled { record: field(&v, "record"), idx: vec![2, 0] };
    assert_eq!(want.record.len(), 1506);
    assert_eq!(settled(&log), Ok(Event::Settled(want.clone())));
    assert_eq!(read(&log), Ok(Event::Settled(want)));
}

#[test]
fn a_log_of_the_other_event_or_of_none_is_refused() {
    let ((pay, _), (transfer, _)) = (case("pay0"), case("transfer"));
    assert_eq!(paid(&transfer), Err(Refused::NotTheLog));
    assert_eq!(settled(&pay), Err(Refused::NotTheLog));
    let mut other = pay.clone();
    other.topics[0][0] ^= 1;
    assert_eq!(read(&other), Err(Refused::NotTheLog));
    let mut bare = pay;
    bare.topics.truncate(1);
    assert_eq!(read(&bare), Err(Refused::NotTheLog));
}

#[test]
fn a_payment_or_a_record_of_another_length_is_refused() {
    let (mut pay, _) = case("pay0");
    pay.data[3 * 32 + 31] ^= 1;
    assert_eq!(paid(&pay), Err(Refused::Malformed));
    let (mut transfer, _) = case("transfer");
    transfer.data[2 * 32 + 31] ^= 1;
    assert_eq!(settled(&transfer), Err(Refused::Malformed));
}

#[test]
fn more_than_four_indices_or_an_index_past_64_bits_is_refused() {
    let (log, _) = case("transfer");
    let at = log.data.len() - 3 * 32;
    let mut five = log.clone();
    five.data[at + 31] = 5;
    five.data.extend([0u8; 3 * 32]);
    assert_eq!(settled(&five), Err(Refused::Malformed));
    let mut wide = log;
    wide.data[at + 32] = 1;
    assert_eq!(settled(&wide), Err(Refused::Malformed));
}

#[test]
fn every_cut_and_every_moved_offset_is_refused_without_a_panic() {
    for name in ["pay0", "transfer"] {
        let (log, _) = case(name);
        for n in 0..log.data.len() {
            let cut = Log { topics: log.topics.clone(), data: log.data[..n].to_vec() };
            assert_eq!(read(&cut), Err(Refused::Malformed), "{name} cut at {n}");
        }
        for word in 0..4 {
            for byte in 0..32 {
                let mut moved = log.clone();
                moved.data[word * 32 + byte] ^= 0x80;
                let _ = read(&moved);
            }
        }
    }
}
