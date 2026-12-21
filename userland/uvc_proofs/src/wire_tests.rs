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
//! Proofs for the USB Video Class core, run on the host against the
//! The camera wire: a request is taken only whole, its body exactly the
//! length its header names, and a reply carries a full frame piece
//! without cutting it.

use crate::wire::{decode, reply, Request, CHUNK, HDR_LEN, MAGIC, OP_READ_FRAME, REPLY_MAX};
use crate::wire::{OP_STOP, VERSION};

fn request(op: u16, id: u32, body: &[u8], said: u32) -> Vec<u8> {
    let mut m = vec![0u8; HDR_LEN];
    m[0..4].copy_from_slice(&MAGIC.to_le_bytes());
    m[4..6].copy_from_slice(&VERSION.to_le_bytes());
    m[6..8].copy_from_slice(&op.to_le_bytes());
    m[12..16].copy_from_slice(&id.to_le_bytes());
    m[16..20].copy_from_slice(&said.to_le_bytes());
    m.extend_from_slice(body);
    m
}

#[test]
fn a_request_is_taken_only_with_all_the_body_it_names() {
    let body: Vec<u8> = (0..40).collect();
    for said in 0..=48u32 {
        for cut in 0..=HDR_LEN + body.len() {
            let m = request(OP_READ_FRAME, 7, &body, said);
            let got = decode(&m[..cut]);
            let whole = cut >= HDR_LEN && said as usize <= cut - HDR_LEN;
            assert_eq!(got.is_some(), whole, "said {said}, {cut} bytes");
            if let Some((req, b)) = got {
                assert_eq!((req.op, req.id), (OP_READ_FRAME, 7));
                assert_eq!(b, &body[..said as usize]);
            }
        }
    }
    assert!(decode(&request(OP_STOP, 1, &[], u32::MAX)).is_none(), "a length past memory");
}

#[test]
fn a_request_of_another_magic_or_version_is_refused() {
    let good = request(OP_STOP, 1, &[], 0);
    assert!(decode(&good).is_some());
    for i in 0..6 {
        let mut m = good.clone();
        m[i] ^= 0x80;
        assert!(decode(&m).is_none(), "byte {i} changed");
    }
}

#[test]
fn a_whole_frame_piece_fits_one_reply() {
    let req = Request { op: OP_READ_FRAME, id: 9 };
    let data: Vec<u8> = (0..12 + CHUNK).map(|i| i as u8).collect();
    let mut tx = vec![0u8; REPLY_MAX];
    let n = reply(&mut tx, &req, 0, &data);
    assert_eq!(n, REPLY_MAX);
    assert_eq!(u32::from_le_bytes(tx[16..20].try_into().unwrap()) as usize, 4 + data.len());
    assert_eq!(&tx[24..n], &data[..]);
}

#[test]
fn a_reply_longer_than_its_buffer_is_cut_to_it_and_says_so() {
    let req = Request { op: OP_READ_FRAME, id: 9 };
    let data = vec![0xA5u8; 100];
    for room in HDR_LEN + 4..HDR_LEN + 4 + 120 {
        let mut tx = vec![0u8; room];
        let n = reply(&mut tx, &req, -11, &data);
        let kept = data.len().min(room - HDR_LEN - 4);
        assert_eq!(n, HDR_LEN + 4 + kept);
        assert_eq!(u32::from_le_bytes(tx[16..20].try_into().unwrap()) as usize, 4 + kept);
        assert_eq!(i32::from_le_bytes(tx[20..24].try_into().unwrap()), -11);
    }
}
