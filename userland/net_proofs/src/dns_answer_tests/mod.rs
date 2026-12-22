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

//! Which record in a response is the answer: one of the type asked for, owned
//! by the name asked for or by a name the CNAME chain from it leads to, read
//! through compression pointers that only ever point back.

use alloc::vec::Vec;

use crate::dns::{first_address, HDR_LEN};

mod chain;
mod noise;
mod pointers;
mod strict;

const A: u16 = 1;

const CNAME: u16 = 5;

const AAAA: u16 = 28;

/// A name in wire form, uncompressed.
fn name(dotted: &str) -> Vec<u8> {
    let mut out = Vec::new();
    for label in dotted.split('.').filter(|l| !l.is_empty()) {
        out.push(label.len() as u8);
        out.extend_from_slice(label.as_bytes());
    }
    out.push(0);
    out
}

/// A response header and one question, `qtype` for `qname`.
fn response(qname: &str, qtype: u16, answers: u16) -> Vec<u8> {
    let mut m = alloc::vec![0x12, 0x34, 0x81, 0x80, 0, 1, 0, answers as u8, 0, 0, 0, 0];
    m.extend_from_slice(&name(qname));
    m.extend_from_slice(&qtype.to_be_bytes());
    m.extend_from_slice(&[0, 1]);
    m
}

/// Append a record: owner as given (wire bytes, may be a pointer), then type,
/// class IN, TTL and the data.
fn record(m: &mut Vec<u8>, owner: &[u8], rtype: u16, ttl: u32, rdata: &[u8]) {
    m.extend_from_slice(owner);
    m.extend_from_slice(&rtype.to_be_bytes());
    m.extend_from_slice(&[0, 1]);
    m.extend_from_slice(&ttl.to_be_bytes());
    m.extend_from_slice(&(rdata.len() as u16).to_be_bytes());
    m.extend_from_slice(rdata);
}

/// A pointer to the question name.
const QNAME: [u8; 2] = [0xC0, HDR_LEN as u8];

fn answer_v4(m: &[u8]) -> Option<[u8; 4]> {
    first_address(m).ok().and_then(|(_, a)| a).and_then(|a| a.ipv4)
}
