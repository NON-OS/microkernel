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

//! A request on the wire, both ways.

use crate::protocol::{
    answer, parse, reply, request as encode, HEADER, MAGIC, MAX_REQUEST, OP_SEND, VERSION,
};

fn request(op: u16, rid: u32, body: &[u8]) -> Vec<u8> {
    let mut b = Vec::new();
    b.extend_from_slice(&MAGIC.to_le_bytes());
    b.extend_from_slice(&VERSION.to_le_bytes());
    b.extend_from_slice(&op.to_le_bytes());
    b.extend_from_slice(&rid.to_le_bytes());
    b.extend_from_slice(&(body.len() as u32).to_le_bytes());
    b.extend_from_slice(body);
    b
}

#[test]
fn a_request_reads_only_when_whole_and_its_own() {
    let r = request(OP_SEND, 7, &[1, 2, 3]);
    let p = parse(&r).expect("whole");
    assert_eq!((p.op, p.rid, p.body), (OP_SEND, 7, &[1u8, 2, 3][..]));
    assert_eq!(parse(&r[..r.len() - 1]), None, "short of its body");
    let mut long = r.clone();
    long.push(0);
    assert_eq!(parse(&long), None, "past its body");
    let mut magic = r.clone();
    magic[0] ^= 1;
    assert_eq!(parse(&magic), None);
    let mut version = r.clone();
    version[4] = 2;
    assert_eq!(parse(&version), None);
    assert_eq!(
        parse(&request(OP_SEND, 1, &vec![0; MAX_REQUEST - HEADER + 1])),
        None,
        "over the largest"
    );
    assert_eq!(parse(&[]), None);
}

#[test]
fn a_client_writes_what_net_raw_reads_and_reads_what_it_answers() {
    let mut out = [0u8; 64];
    let n = encode(&mut out, OP_SEND, 41, &[9, 8, 7]).unwrap();
    assert_eq!(&out[..n], &request(OP_SEND, 41, &[9, 8, 7])[..]);
    let r = parse(&out[..n]).unwrap();
    let mut back = [0u8; 64];
    let m = reply(&mut back, r.op, r.rid, -6, &[4]).unwrap();
    assert_eq!(answer(&back[..m], OP_SEND, 41), Some((-6, &[4u8][..])));
    assert_eq!(answer(&back[..m], OP_SEND, 42), None, "another request's reply");
    assert_eq!(answer(&back[..m], 3, 41), None, "another op's reply");
    assert_eq!(answer(&back[..m - 1], OP_SEND, 41), None, "short");
    assert_eq!(encode(&mut [0u8; 18], OP_SEND, 1, &[1, 2, 3]), None, "does not fit");
}
