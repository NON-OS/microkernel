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

//! ASK_TRUST_KEY from the Marketplace: which requests raise the trust
//! prompt, and what Trust sends the market and reads back from it.

use nonos_market_proto::{HDR_LEN, MAGIC, OP_TRUST_LOCAL, VERSION};

use crate::protocol::OP_ASK_TRUST_KEY;
use crate::state::trust_ask::{check, decode, trust_frame, trust_status, Refusal};

/// The key 0x00, 0x01, ... 0x1f.
pub(crate) fn key() -> [u8; 32] {
    core::array::from_fn(|i| i as u8)
}

fn ask(name: &[u8], listing: &[u8]) -> Vec<u8> {
    let mut out = key().to_vec();
    out.push(name.len() as u8);
    out.extend_from_slice(name);
    out.extend_from_slice(listing);
    out
}

#[test]
fn a_well_formed_ask_from_the_store_raises_the_prompt() {
    assert_eq!(OP_ASK_TRUST_KEY, 0x0016);
    let got = check(true, &ask(b"Hello App", b"community.hello"), false, 7).unwrap();
    assert_eq!(got.key, key());
    assert_eq!(got.name, b"Hello App");
    assert_eq!(got.raised, 7);
    let long = [b'a'; 64];
    let listing = [b"community.".as_slice(), &[b'x'; 54]].concat();
    assert!(decode(&ask(&long, &listing), 0).is_some(), "64-byte name and id");
}

#[test]
fn every_refusal_and_its_order() {
    let good = ask(b"hello", b"community.hello");
    assert_eq!(check(false, &good, false, 0).err(), Some(Refusal::NotStore));
    assert_eq!(check(false, b"", true, 0).err(), Some(Refusal::NotStore), "sender first");
    assert_eq!(check(true, b"", true, 0).err(), Some(Refusal::Malformed), "then the body");
    assert_eq!(check(true, &good, true, 0).err(), Some(Refusal::Busy), "one prompt at a time");
    for short in [&good[..0], &good[..31], &good[..32], &good[..33]] {
        assert!(decode(short, 0).is_none(), "{} bytes", short.len());
    }
    let mut overlong = good.clone();
    overlong[32] = 200;
    assert!(decode(&overlong, 0).is_none(), "a name past the body");
    for name in [&b""[..], &[b'a'; 65], b"tab\there", b"caf\xc3\xa9", b"nul\0"] {
        assert!(decode(&ask(name, b"community.hello"), 0).is_none(), "{name:?}");
    }
    let too_long = [b"community.".as_slice(), &[b'x'; 55]].concat();
    for id in [&b""[..], b"community.", b"linux.htop", b"nonos.files", b"Community.x", b"community"]
        .into_iter()
        .chain([b"community.a b".as_slice(), b"community.\x7f", &too_long])
    {
        assert!(decode(&ask(b"hello", id), 0).is_none(), "{}", String::from_utf8_lossy(id));
    }
}

#[test]
fn trust_sends_the_market_exactly_the_key() {
    let tx = trust_frame(&key(), false, 0x1234).unwrap();
    assert_eq!(tx.len(), HDR_LEN + 32);
    assert_eq!(&tx[0..4], &MAGIC.to_le_bytes());
    assert_eq!(&tx[4..6], &VERSION.to_le_bytes());
    assert_eq!(&tx[6..8], &OP_TRUST_LOCAL.to_le_bytes());
    assert_eq!(OP_TRUST_LOCAL, 11);
    assert_eq!(&tx[12..16], &0x1234u32.to_le_bytes());
    assert_eq!(&tx[16..20], &32u32.to_le_bytes());
    assert_eq!(&tx[HDR_LEN..], &key());
}

pub(crate) fn reply(op: u16, id: u32, status: i32) -> Vec<u8> {
    let mut rx = trust_frame(&[0; 32], false, id).unwrap()[..HDR_LEN].to_vec();
    rx[6..8].copy_from_slice(&op.to_le_bytes());
    rx[16..20].copy_from_slice(&4u32.to_le_bytes());
    rx.extend_from_slice(&status.to_le_bytes());
    rx
}

#[test]
fn only_the_answer_to_this_request_is_read() {
    assert_eq!(trust_status(&reply(OP_TRUST_LOCAL, 9, 0), false, 9), Some(0));
    assert_eq!(trust_status(&reply(OP_TRUST_LOCAL, 9, -1), false, 9), Some(-1));
    assert_eq!(trust_status(&reply(OP_TRUST_LOCAL, 8, 0), false, 9), None, "another request");
    assert_eq!(trust_status(&reply(6, 9, 0), false, 9), None, "another op");
    assert_eq!(trust_status(&reply(OP_TRUST_LOCAL, 9, 0)[..20], false, 9), None, "cut short");
}
