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

use super::{e, framed, reseal, sample};
use crate::{parse, Kind, Refusal, HEAD};

fn edited(f: impl FnOnce(&mut Vec<u8>)) -> Result<usize, Refusal> {
    let mut b = sample();
    f(&mut b);
    reseal(&mut b);
    parse(&b).map(|p| p.len())
}

#[test]
fn every_single_bit_flip_is_refused() {
    let b = sample();
    for i in 0..b.len() * 8 {
        let mut f = b.clone();
        f[i / 8] ^= 1 << (i % 8);
        assert!(parse(&f).is_err(), "bit {i} flipped still parses");
    }
}

#[test]
fn each_frame_fault_is_named() {
    assert_eq!(edited(|b| b[0] = b'X'), Err(Refusal::Magic));
    assert_eq!(edited(|b| b[4] = b'2'), Err(Refusal::Magic));
    assert_eq!(edited(|b| b[5] = 2), Err(Refusal::Magic));
    assert_eq!(edited(|b| b[7] = 1), Err(Refusal::Flags));
    assert_eq!(edited(|b| b[HEAD - 2] = 0), Err(Refusal::Count));
    assert_eq!(edited(|b| b[HEAD - 2] = 3), Err(Refusal::Trailing));
    assert_eq!(edited(|b| b[HEAD - 2] = 5), Err(Refusal::Length));
    assert_eq!(edited(|b| b[HEAD] = 9), Err(Refusal::Kind));
    assert_eq!(edited(|b| b[HEAD] = 3), Err(Refusal::Order));
    assert_eq!(edited(|b| b[HEAD + 2] = 0), Err(Refusal::Length));
    assert_eq!(edited(|b| b[HEAD + 2] = 200), Err(Refusal::Length));
}

#[test]
fn a_byte_after_the_digest_or_a_short_file_is_refused() {
    let mut b = sample();
    b.push(0);
    assert!(parse(&b).is_err());
    assert_eq!(parse(&sample()[..HEAD + 31]).map(|p| p.len()), Err(Refusal::Size));
}

#[test]
fn a_file_past_the_limit_is_refused_before_it_is_read() {
    let b = vec![0u8; crate::MAX_BYTES + 1];
    assert_eq!(parse(&b).map(|p| p.len()), Err(Refusal::Size));
}

#[test]
fn a_second_device_statement_is_refused() {
    let entries = [e(Kind::Device, b"one"), e(Kind::Device, b"two")];
    assert_eq!(parse(&framed(&entries)).map(|p| p.len()), Err(Refusal::Order));
}

#[test]
fn a_kind_out_of_order_is_refused() {
    let entries = [e(Kind::Device, b"d"), e(Kind::Capsule, b"t"), e(Kind::Isolation, b"i")];
    assert_eq!(parse(&framed(&entries)).map(|p| p.len()), Err(Refusal::Order));
}

#[test]
fn bytes_after_the_digest_are_refused() {
    for extra in [&[0u8][..], &[0; 32][..]] {
        let mut b = sample();
        b.extend_from_slice(extra);
        assert!(parse(&b).is_err());
        reseal(&mut b);
        assert!(parse(&b).is_err(), "{} bytes after the digest, resealed", extra.len());
    }
}
