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
//! Whole messages read back as they were written, token arrays included.

use super::samples::*;
use tide_abi::{read, write, write_failure, Body, Frame, Op, Status, Submit, TokensReply};

#[test]
fn submit_with_its_tokens() {
    let mut buf = [0u8; 256];
    let input = [151_644, 872, 198];
    let stop = [151_645, 151_643];
    let n = write(&mut buf, Frame::request(Op::Submit), &submit(), &[&input, &stop]).unwrap();
    assert_eq!(n, Frame::SIZE + Submit::SIZE + 4 * 5);
    let mut m = read(&buf[..n]).unwrap();
    assert_eq!(m.frame, Frame::request(Op::Submit));
    let s = Submit::get(&mut m.body).unwrap();
    assert_eq!(s, submit());
    let got_in: Vec<u32> = m.body.tokens(s.n_input).unwrap().iter().collect();
    let got_stop: Vec<u32> = m.body.tokens(s.n_stop).unwrap().iter().collect();
    m.body.finish().unwrap();
    assert_eq!((got_in.as_slice(), got_stop.as_slice()), (&input[..], &stop[..]));
}

#[test]
fn every_body_round_trips() {
    fn again<B: Body + PartialEq + core::fmt::Debug>(b: B, tails: &[&[u32]]) {
        let mut buf = vec![0u8; 1024];
        let n = write(&mut buf, Frame::reply(Op::Status, 0), &b, tails).unwrap();
        let mut m = read(&buf[..n]).unwrap();
        assert_eq!(B::get(&mut m.body).unwrap(), b);
    }
    again(open_model(), &[]);
    again(model_info(), &[]);
    again(open_session(), &[]);
    again(submit(), &[&[1, 2, 3], &[4, 5]]);
    again(poll(), &[]);
    again(tokens_reply(), &[&[9, 8]]);
    again(status(), &[]);
    again(receipt(), &[]);
}

#[test]
fn a_failed_reply_is_the_frame_alone() {
    let mut buf = [0u8; 64];
    let n = write_failure(&mut buf, Op::Submit, -16).unwrap();
    assert_eq!(n, Frame::SIZE);
    let m = read(&buf[..n]).unwrap();
    assert_eq!(m.frame, Frame::reply(Op::Submit, -16));
    m.body.finish().unwrap();
}

#[test]
fn a_reply_with_no_body() {
    let mut buf = [0u8; 128];
    let n = write(&mut buf, Frame::reply(Op::Status, 0), &Status::default(), &[]).unwrap();
    assert_eq!(n, Frame::SIZE + Status::SIZE);
    let reply = TokensReply { n_tokens: 0, ..tokens_reply() };
    let n = write(&mut buf, Frame::reply(Op::Poll, 0), &reply, &[]).unwrap();
    assert_eq!(n, Frame::SIZE + TokensReply::SIZE);
}
