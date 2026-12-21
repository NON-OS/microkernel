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

//! capsule_power's request frame: a 20-octet header of magic, version,
//! op, flags, a reserved half-word, the request id and the payload's
//! length; refused short, under another magic or version, or when the
//! payload runs past the frame, with the request still named. A reply
//! is the same header around a status.

use crate::protocol::{parse, response_header, write_status, Request};
use crate::protocol::{E_BAD_LEN, E_BAD_MAGIC, E_BAD_VERSION, HDR_LEN, MAGIC, STATUS_LEN, VERSION};

fn frame(op: u16, id: u32, payload: &[u8], stated: u32) -> Vec<u8> {
    let mut f = vec![0u8; HDR_LEN];
    response_header(&mut f, &Request { op, flags: 0x0102, request_id: id }, stated);
    [f, payload.to_vec()].concat()
}

#[test]
fn a_request_reads_to_its_op_id_and_payload() {
    let f = frame(3, 0xa1b2_c3d4, &[9, 8, 7], 2);
    let (req, payload) = parse(&f).ok().unwrap();
    assert_eq!(
        (req.op, req.flags, req.request_id, payload),
        (3, 0x0102, 0xa1b2_c3d4, &[9u8, 8][..])
    );
    assert_eq!(&f[..4], &MAGIC.to_le_bytes(), "the magic leads");
    assert_eq!(&f[4..6], &VERSION.to_le_bytes());
}

#[test]
fn each_refusal_names_its_cause_and_the_request() {
    let code = |f: &[u8]| parse(f).err().map(|(r, c)| (r.request_id, c));
    let good = frame(1, 77, &[1, 2], 2);
    for n in 0..HDR_LEN {
        assert_eq!(code(&good[..n]), Some((0, E_BAD_LEN)), "{n} octets");
    }
    let mut magic = good.clone();
    magic[0] ^= 1;
    let mut version = good.clone();
    version[4] = 2;
    assert_eq!(
        (code(&magic), code(&version)),
        (Some((77, E_BAD_MAGIC)), Some((77, E_BAD_VERSION)))
    );
    assert_eq!(code(&frame(1, 77, &[1, 2], 3)), Some((77, E_BAD_LEN)), "a payload past the frame");
}

#[test]
fn a_reply_carries_its_status_after_the_header() {
    let mut out = vec![0u8; HDR_LEN + STATUS_LEN];
    response_header(&mut out, &Request { op: 2, flags: 0, request_id: 5 }, STATUS_LEN as u32);
    write_status(&mut out, -38);
    let (req, payload) = parse(&out).ok().unwrap();
    assert_eq!((req.op, req.request_id, payload), (2, 5, &(-38i32).to_le_bytes()[..]));
}
