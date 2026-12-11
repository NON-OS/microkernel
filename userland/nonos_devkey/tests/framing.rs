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

use nonos_devkey::client::{key, key_request, publish_request, published, EINVAL};
use nonos_devkey::wire::{
    parse_key, parse_publish, put_index, HDR_LEN, OP_DEV_KEY, OP_DEV_PUBLISH,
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
fn a_key_request_is_its_header_and_pid_alone() {
    let f = key_request(9, 77);
    assert_eq!((op(&f), &f[..4]), (OP_DEV_KEY, &9u32.to_le_bytes()[..]));
    assert_eq!(parse_key(&f[HDR_LEN..]), Some(77));
    let mut long = f[HDR_LEN..].to_vec();
    long.push(0);
    assert_eq!(parse_key(&long), None, "a byte past the pid");
    assert_eq!(parse_key(&f[HDR_LEN..HDR_LEN + 3]), None, "a short pid");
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
fn the_publish_reply_is_the_sealed_index_whole() {
    let body = put_index(b"index").unwrap();
    assert_eq!(published(&reply(4, 0, &body), 4), Ok(b"index".to_vec()));
    let mut extra = body.clone();
    extra.push(0);
    assert_eq!(published(&reply(4, 0, &extra), 4), Err(EINVAL));
    assert_eq!(published(&reply(4, 0, &body[..6]), 4), Err(EINVAL));
    assert_eq!(published(&reply(4, 0, &put_index(b"").unwrap()), 4), Err(EINVAL), "empty");
    assert_eq!(published(&reply(4, 3, &body), 4), Err(EINVAL), "a positive status");
}
