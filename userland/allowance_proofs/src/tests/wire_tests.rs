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

//! The frames: what a caller writes the keyring reads back as meant, a
//! byte too many or too few is refused, and each refusal has its status.

use nonos_allowance::client::{allow, read_refused, refused, spend};
use nonos_allowance::wire::{caller, parse_allow, parse_refused, parse_spend, put_refused, status};
use nonos_allowance::{Allowance, Log, Refusal};

fn sample() -> Allowance {
    Allowance {
        agent: [3; 32],
        key: 9,
        owner_pid: 44,
        chain: 11_155_111,
        max_fee: 3_000_000_000_000_000,
        limit: 1_000_000,
        spent: 0,
        fees: 0,
        expires: u64::MAX,
        recipients: vec![[1; 20], [2; 20]],
    }
}

#[test]
fn allow_reads_back_as_written() {
    let frame = allow(44, &sample(), 5_000);
    let (pid, body) = caller(&frame).unwrap_or_else(|| panic!("no pid"));
    assert_eq!(pid, 44);
    assert_eq!(parse_allow(body, 44, u64::MAX - 5_000), Some(sample()));
    assert_eq!(parse_allow(&body[..body.len() - 1], 44, 0), None);
    assert_eq!(parse_allow(&[body, &[0]].concat(), 44, 0), None);
}

#[test]
fn spend_and_refused_read_back() {
    let frame = spend(20, &[5; 32], b"tx");
    let (pid, body) = caller(&frame).unwrap_or_else(|| panic!("no pid"));
    assert_eq!((pid, parse_spend(body)), (20, Some(([5; 32], &b"tx"[..]))));
    let frame = refused(20, 7);
    assert_eq!(caller(&frame).and_then(|(_, b)| parse_refused(b)), Some(7));
    assert_eq!(parse_refused(&[0; 3]), None);
}

#[test]
fn the_refusal_list_reads_back_from_where_it_was_asked() {
    let mut log = Log::default();
    log.record([1; 32], [2; 20], 300, Refusal::OverLimit);
    log.record([1; 32], [3; 20], 4, Refusal::Recipient);
    let all = read_refused(&put_refused(&log, 0)).unwrap_or_default();
    assert_eq!(all, log.iter().copied().collect::<Vec<_>>());
    let later = read_refused(&put_refused(&log, 1)).unwrap_or_default();
    assert_eq!(later.iter().map(|r| r.why).collect::<Vec<_>>(), [Refusal::Recipient]);
    let body = put_refused(&log, 0);
    assert_eq!(read_refused(&body[..body.len() - 1]), None);
}

#[test]
fn each_refusal_has_its_status() {
    let codes = [
        Refusal::NoAllowance,
        Refusal::Recipient,
        Refusal::OverLimit,
        Refusal::NotTransfer,
        Refusal::Full,
        Refusal::Recipients,
    ]
    .map(status);
    assert_eq!(codes, [-2, -13, -122, -22, -28, -22]);
}
