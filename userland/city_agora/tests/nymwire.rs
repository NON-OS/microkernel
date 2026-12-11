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
//! The net.nym wire as a city speaks it: the header of a request, a reply read
//! back, and batched records joined into whole messages across reads, with
//! strays and oversized messages dropped.

use city_agora::nymwire::*;

fn record(flags: u8, bytes: &[u8]) -> Vec<u8> {
    let mut out = vec![flags];
    out.extend_from_slice(&(bytes.len() as u32).to_le_bytes());
    out.extend_from_slice(bytes);
    out
}

#[test]
fn a_request_reads_back_as_a_reply_would() {
    let req = request(OP_SEND, 77, b"body");
    assert_eq!(req.len(), HDR_LEN + 4);
    assert_eq!(u16::from_le_bytes([req[6], req[7]]), OP_SEND);
    assert_eq!(reply(&req), Some((0, &b"body"[..])));
    assert_eq!(reply(&req[..HDR_LEN + 3]), None);
    let mut other = req.clone();
    other[0] ^= 1;
    assert_eq!(reply(&other), None);
}

#[test]
fn records_join_across_reads_and_strays_are_dropped() {
    let mut j = Joiner::new();
    let mut first = record(0, b"whole");
    first.extend(record(FLAG_MORE, b"he"));
    assert_eq!(j.take(&first), vec![b"whole".to_vec()]);
    let mut second = record(FLAG_CONT | FLAG_MORE, b"ll");
    second.extend(record(FLAG_CONT, b"o"));
    second.extend(record(FLAG_CONT, b"stray"));
    assert_eq!(j.take(&second), vec![b"hello".to_vec()]);
    let big = vec![1u8; JOIN_MAX + 1];
    let mut third = record(0, &big);
    third.extend(record(0, b"after"));
    assert_eq!(j.take(&third), vec![b"after".to_vec()]);
    let mut cut = record(0, b"cut short");
    cut.truncate(cut.len() - 1);
    assert!(j.take(&cut).is_empty());
}
