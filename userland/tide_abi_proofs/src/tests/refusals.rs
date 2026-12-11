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
//! A frame that disagrees with itself is refused with the errno the ABI
//! page names, never read in part.

use super::samples::*;
use tide_abi::{
    errno, read, write, write_failure, Body, Frame, Op, OpenSession, Reader, Submit, WireError,
    MAX_FRAME_BYTES,
};

fn framed(op: Op, body: &impl Body, tails: &[&[u32]]) -> Vec<u8> {
    let mut buf = vec![0u8; 512];
    let n = write(&mut buf, Frame::request(op), body, tails).unwrap();
    buf.truncate(n);
    buf
}

#[test]
fn header_refusals() {
    let good = framed(Op::Poll, &poll(), &[]);
    let with = |at: usize, v: u8| {
        let mut b = good.clone();
        b[at] = v;
        read(&b).err()
    };
    assert_eq!(with(0, b'X'), Some(WireError::BadMagic));
    assert_eq!(with(4, 2), Some(WireError::BadVersion));
    assert_eq!(with(6, 99), Some(WireError::UnknownOp));
    assert_eq!(WireError::UnknownOp.errno(), errno::ENOSYS);
    assert_eq!(with(8, 2), Some(WireError::BadValue), "an undefined flag");
    assert_eq!(with(10, 1), Some(WireError::BadValue), "reserved");
    assert_eq!(with(12, 0xF0), Some(WireError::BadValue), "a request carrying a status");
    assert_eq!(read(&good[..15]).err(), Some(WireError::Short));
    assert_eq!(read(&vec![0u8; MAX_FRAME_BYTES + 1]).err(), Some(WireError::TooBig));
}

#[test]
fn counts_must_match_the_bytes() {
    let bytes = framed(Op::Submit, &submit(), &[&[1, 2, 3], &[4, 5]]);
    let parse = |b: &[u8]| -> Result<(), WireError> {
        let mut m = read(b)?;
        let s = Submit::get(&mut m.body)?;
        m.body.tokens(s.n_input)?;
        m.body.tokens(s.n_stop)?;
        m.body.finish()
    };
    assert_eq!(parse(&bytes), Ok(()));
    assert_eq!(parse(&bytes[..bytes.len() - 4]), Err(WireError::Short));
    let mut longer = bytes.clone();
    longer.extend_from_slice(&[0; 4]);
    assert_eq!(parse(&longer), Err(WireError::Trailing));
    let mut buf = [0u8; 256];
    let wrong = write(&mut buf, Frame::request(Op::Submit), &submit(), &[&[1, 2], &[4, 5]]);
    assert_eq!(wrong, Err(WireError::BadValue), "the writer holds the counts too");
}

#[test]
fn bodies_refuse_what_they_cannot_mean() {
    let session =
        |s: OpenSession| OpenSession::get(&mut Reader::new(&super::layout_check::encoded(&s)));
    assert!(session(open_session()).is_ok());
    assert!(session(OpenSession { model: 0, ..open_session() }).is_err());
    assert!(
        session(OpenSession { draft: 0, ..open_session() }).is_err(),
        "draft_k without a draft"
    );
    assert!(
        session(OpenSession { draft_k: 0, ..open_session() }).is_err(),
        "a draft proposing nothing"
    );
    assert!(session(OpenSession { draft_k: 17, ..open_session() }).is_err());
    let submit_ok =
        |s: Submit| Submit::get(&mut Reader::new(&super::layout_check::encoded(&s))).is_ok();
    assert!(!submit_ok(Submit { top_p_16: 0, ..submit() }));
    assert!(!submit_ok(Submit { top_p_16: 65_537, ..submit() }));
    assert!(!submit_ok(Submit { session: 0, ..submit() }));
    assert!(!submit_ok(Submit { n_input: 0, max_new: 0, n_stop: 0, ..submit() }));
}

#[test]
fn small_buffers_and_bad_failures() {
    let mut tiny = [0u8; 20];
    let r = write(&mut tiny, Frame::request(Op::Poll), &poll(), &[]);
    assert_eq!(r, Err(WireError::TooBig));
    assert_eq!(WireError::TooBig.errno(), errno::E2BIG);
    assert_eq!(write_failure(&mut tiny, Op::Poll, 0), Err(WireError::BadValue));
}
