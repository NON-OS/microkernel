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
//! The developer key frames, both ways: what a Terminal sends is what the
//! keyring parses, and each reply reads back or is refused whole.

use nonos_devkey::client::{
    answer, done_request, key, key_request, publish_request, withdraw_request, withdrawn, Answer,
    EINVAL,
};
use nonos_devkey::wire::{
    parse_done, parse_key, parse_publish, put_index, APP_MAX, EINPROGRESS, HDR_LEN, OPS,
    OP_DEV_KEY, OP_DEV_PUBLISH, OP_DEV_PUBLISH_DONE, OP_DEV_PUBLISH_WITHDRAW,
};

fn op(frame: &[u8]) -> u16 {
    u16::from_le_bytes([frame[4], frame[5]])
}

fn reply(seq: u32, status: i32, body: &[u8]) -> Vec<u8> {
    let mut r = seq.to_le_bytes().to_vec();
    r.extend_from_slice(&status.to_le_bytes());
    r.extend_from_slice(body);
    r
}

#[test]
fn a_key_request_names_the_app_whose_key_it_asks_for() {
    let f = key_request(9, 77, b"hello").unwrap();
    assert_eq!((op(&f), &f[..4]), (OP_DEV_KEY, &9u32.to_le_bytes()[..]));
    assert_eq!(parse_key(&f[HDR_LEN..]), Some((77, &b"hello"[..])));
    let mut long = f[HDR_LEN..].to_vec();
    long.push(0);
    assert_eq!(parse_key(&long), None, "a byte past the name");
    assert_eq!(parse_key(&f[HDR_LEN..HDR_LEN + 3]), None, "a short pid");
    let empty = key_request(9, 77, b"").unwrap();
    assert_eq!(parse_key(&empty[HDR_LEN..]), None, "no app named");
    let over = key_request(9, 77, &[b'a'; APP_MAX + 1]).unwrap();
    assert_eq!(parse_key(&over[HDR_LEN..]), None, "a name past APP_MAX");
    let most = key_request(9, 77, &[b'a'; APP_MAX]).unwrap();
    assert!(parse_key(&most[HDR_LEN..]).is_some());
}

#[test]
fn a_withdraw_carries_its_ticket_and_answers_with_nothing() {
    let f = withdraw_request(6, 77, 41);
    assert_eq!(op(&f), OP_DEV_PUBLISH_WITHDRAW);
    assert_eq!(parse_done(&f[HDR_LEN..]), Some((77, 41)));
    assert_eq!(OPS, [OP_DEV_KEY, OP_DEV_PUBLISH, OP_DEV_PUBLISH_DONE, OP_DEV_PUBLISH_WITHDRAW]);
    assert_eq!(OP_DEV_PUBLISH_WITHDRAW, 63);
    assert_eq!(withdrawn(&reply(6, 0, &[]), 6), Ok(()));
    assert_eq!(withdrawn(&reply(6, 0, &[1]), 6), Err(EINVAL), "a body after it");
    assert_eq!(withdrawn(&reply(5, 0, &[]), 6), Err(EINVAL), "another request");
    assert_eq!(withdrawn(&reply(6, -13, &[]), 6), Err(-13));
}

#[test]
fn a_publish_request_carries_exactly_its_proposal() {
    let f = publish_request(4, 77, b"proposal").unwrap();
    assert_eq!(op(&f), OP_DEV_PUBLISH);
    assert_eq!(parse_publish(&f[HDR_LEN..]), Some((77, &b"proposal"[..])));
    let mut trailing = f[HDR_LEN..].to_vec();
    trailing.push(1);
    assert_eq!(parse_publish(&trailing), None);
    assert_eq!(parse_publish(&f[HDR_LEN..f.len() - 1]), None, "truncated");
    assert_eq!(parse_publish(&f[HDR_LEN..HDR_LEN + 6]), None, "a cut length");
}

#[test]
fn the_key_reply_is_32_bytes_for_this_request() {
    assert_eq!(key(&reply(9, 0, &[5; 32]), 9), Ok([5; 32]));
    assert_eq!(key(&reply(8, 0, &[5; 32]), 9), Err(EINVAL), "another request");
    assert_eq!(key(&reply(9, 0, &[5; 31]), 9), Err(EINVAL));
    assert_eq!(key(&reply(9, 0, &[5; 33]), 9), Err(EINVAL));
    assert_eq!(key(&reply(9, -13, &[]), 9), Err(-13), "a refusal keeps its status");
    assert_eq!(key(&[0; 7], 0), Err(EINVAL));
}

#[test]
fn a_done_request_carries_exactly_its_ticket() {
    let f = done_request(5, 77, 0x0102_0304_0506_0708);
    assert_eq!(op(&f), OP_DEV_PUBLISH_DONE);
    assert_eq!(parse_done(&f[HDR_LEN..]), Some((77, 0x0102_0304_0506_0708)));
    let mut trailing = f[HDR_LEN..].to_vec();
    trailing.push(0);
    assert_eq!(parse_done(&trailing), None);
    assert_eq!(parse_done(&f[HDR_LEN..f.len() - 1]), None, "a cut ticket");
}

#[test]
fn an_answer_is_pending_with_its_ticket_or_the_sealed_index_whole() {
    let pending = reply(4, EINPROGRESS, &7u64.to_le_bytes());
    assert_eq!(answer(&pending, 4), Ok(Answer::Pending(7)));
    assert_eq!(answer(&reply(4, EINPROGRESS, &[7; 7]), 4), Err(EINVAL), "a cut ticket");
    assert_eq!(answer(&reply(3, EINPROGRESS, &7u64.to_le_bytes()), 4), Err(EINVAL), "another");
    let body = put_index(b"index").unwrap();
    assert_eq!(answer(&reply(4, 0, &body), 4), Ok(Answer::Sealed(b"index".to_vec())));
    let mut extra = body.clone();
    extra.push(0);
    assert_eq!(answer(&reply(4, 0, &extra), 4), Err(EINVAL));
    assert_eq!(answer(&reply(4, 0, &body[..6]), 4), Err(EINVAL));
    assert_eq!(answer(&reply(4, 0, &put_index(b"").unwrap()), 4), Err(EINVAL), "empty");
    assert_eq!(answer(&reply(4, 3, &body), 4), Err(EINVAL), "a positive status");
    assert_eq!(answer(&reply(4, -13, &[]), 4), Err(-13), "a refusal keeps its status");
}
