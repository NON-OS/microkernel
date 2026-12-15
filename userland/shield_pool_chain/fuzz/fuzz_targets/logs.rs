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
//! The logs of the depth 26 pool, as an RPC node hands them over: read or
//! refused without a panic, and a log that reads holds sizes the pool
//! allows and is what the pool emits for what was read.

#![no_main]

use libfuzzer_sys::fuzz_target;
use shield_pool_chain::{paid, read, settled, Event, Log, PAY_TOPIC, TRANSFER_TOPIC};
use stark8::keccak::keccak256;

/// The first byte picks the first topic and how many topics follow, 32
/// bytes each; then the data, or with bit 4 set data in the shape the pool
/// emits built from the bytes left, so the fuzzer reaches each size limit.
fn log_of(data: &[u8]) -> Option<Log> {
    let (&pick, mut rest) = data.split_first()?;
    let mut topics = Vec::new();
    match pick & 3 {
        0 => topics.push(keccak256(PAY_TOPIC.as_bytes())),
        1 => topics.push(keccak256(TRANSFER_TOPIC.as_bytes())),
        _ => {}
    }
    for _ in 0..(pick >> 2) & 3 {
        let (topic, tail) = rest.split_at_checked(32)?;
        topics.push(topic.try_into().ok()?);
        rest = tail;
    }
    let data = if pick & 16 == 0 { rest.to_vec() } else { shaped(pick & 1, rest)? };
    Some(Log { topics, data })
}

/// The data of a Pay (kind 0) or Transfer log built from `rest`: a length
/// off the one size by a signed byte, a count of indices, then fill.
fn shaped(kind: u8, rest: &[u8]) -> Option<Vec<u8>> {
    let (&[off, count, fill], tail) = rest.split_first_chunk::<3>()?;
    let size: usize = if kind == 0 { 1186 } else { 1506 };
    let bytes = vec![fill; size.checked_add_signed(isize::from(off as i8))?];
    let idx: Vec<u64> =
        (0..u64::from(count & 7)).map(|i| i + u64::from(tail.len() as u8)).collect();
    Some(if kind == 0 {
        pay_data(&[fill; 32], &[fill; 20], &bytes)
    } else {
        transfer_data(&bytes, &idx)
    })
}

fn word(n: u64) -> [u8; 32] {
    let mut w = [0; 32];
    w[24..].copy_from_slice(&n.to_be_bytes());
    w
}

/// `bytes` as the ABI puts it in a tail: its length, then the bytes padded
/// to whole words.
fn tail(out: &mut Vec<u8>, bytes: &[u8]) {
    out.extend_from_slice(&word(bytes.len() as u64));
    out.extend_from_slice(bytes);
    out.resize(out.len().next_multiple_of(32), 0);
}

/// The data of `Pay(index, cm, asset, payment)`.
fn pay_data(cm: &[u8; 32], asset: &[u8; 20], payment: &[u8]) -> Vec<u8> {
    let mut data = cm.to_vec();
    data.extend_from_slice(&[0; 12]);
    data.extend_from_slice(asset);
    data.extend_from_slice(&word(96));
    tail(&mut data, payment);
    data
}

/// The data of `Transfer(index, record, idx)`.
fn transfer_data(record: &[u8], idx: &[u64]) -> Vec<u8> {
    let mut data = word(64).to_vec();
    data.extend_from_slice(&word(96 + record.len().next_multiple_of(32) as u64));
    tail(&mut data, record);
    data.extend_from_slice(&word(idx.len() as u64));
    idx.iter().for_each(|&i| data.extend_from_slice(&word(i)));
    data
}

/// The log the pool emits for `event` at queue index `index`.
fn emitted(event: &Event, index: [u8; 32]) -> Log {
    let (topic, data) = match event {
        Event::Paid(p) => (PAY_TOPIC, pay_data(&p.cm, &p.asset, &p.payment)),
        Event::Settled(s) => (TRANSFER_TOPIC, transfer_data(&s.record, &s.idx)),
    };
    Log { topics: vec![keccak256(topic.as_bytes()), index], data }
}

fuzz_target!(|data: &[u8]| {
    let Some(log) = log_of(data) else { return };
    let Ok(event) = read(&log) else { return };
    assert_eq!(log.topics.len(), 2);
    assert_eq!(log.data.len() % 32, 0);
    match &event {
        Event::Paid(p) => {
            assert_eq!(p.payment.len(), 1186);
            assert_eq!(&log.topics[1][..24], &[0; 24]);
            assert_eq!(p.index.to_be_bytes(), log.topics[1][24..]);
            assert_eq!(paid(&log).as_ref(), Ok(&event));
        }
        Event::Settled(s) => {
            assert_eq!(s.record.len(), 1506);
            assert!(s.idx.len() <= 4);
            assert_eq!(settled(&log).as_ref(), Ok(&event));
        }
    }
    let again = emitted(&event, log.topics[1]);
    assert_eq!(read(&again), Ok(event));
});
