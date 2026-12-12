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

//! depart and arrive over engine.tide: a session taken out of one service
//! mid-request as bytes and opened in another makes the tokens and the
//! receipt it makes when it stays, and is gone from the first. Only its
//! opener moves it; an image changed or padded with a byte opens nothing;
//! an image past the reply leaves its session where it was.

use super::forward::open;
use super::service_wire::*;
use crate::host::Tiny;
use tide_abi::{errno, write, Arrive, Arrived, Body, Frame, Handle, Image, Op, Poll};
use tide_abi::{Reader, Receipt, Status, Submit, TokensReply};
use tide_engine::service::Service;

/// A service with the test model open, and a session of it asked for
/// eight tokens of three, run for `waves` waves.
pub(super) fn started(h: &mut Tiny, waves: usize) -> (Service, u32, u64) {
    let mut svc = Service::default();
    let model = open_model(&mut svc, h, h.kept[0].sha256);
    let (_, sess) = call(&mut svc, h, Op::OpenSession, &session(model, 0, 0), &[]);
    let sess = get::<Handle>(&sess).id;
    let (st, _) =
        call(&mut svc, h, Op::Submit, &Submit { max_new: 8, ..submit(sess, 3) }, &[&[1, 2, 3]]);
    assert_eq!(st, 0);
    for _ in 0..waves {
        svc.step(h, 8).unwrap();
    }
    (svc, model, sess)
}

/// Runs to the end; the tokens of the session and the receipt of `req`.
pub(super) fn finished(
    svc: &mut Service,
    h: &mut Tiny,
    sess: u64,
    req: u64,
) -> (Vec<u32>, Receipt) {
    while svc.busy() {
        svc.step(h, 8).unwrap();
    }
    let ask = Poll { session: sess, max_tokens: 64, timeout_ms: 0 };
    let (_, body) = call(svc, h, Op::Poll, &ask, &[]);
    let reply: TokensReply = get(&body);
    let tail = Reader::new(&body[TokensReply::SIZE..]).tokens(reply.n_tokens).unwrap();
    let (_, r) = call(svc, h, Op::Receipt, &Handle { id: req }, &[]);
    (tail.iter().collect(), get(&r))
}

#[test]
fn a_session_moved_as_bytes_answers_as_where_it_stayed() {
    let models = [open("qwen3")];
    let kept = kept(&models);
    let mut h = Tiny::new(&kept);
    let (mut stays, _, sess) = started(&mut h, 0);
    let (stayed, receipt) = finished(&mut stays, &mut h, sess, 1 << 40 | 1);
    let (mut a, _, sess) = started(&mut h, 2);
    assert_eq!(call_as(41, &mut a, &mut h, Op::Depart, &Handle { id: sess }, &[]).0, errno::ENOENT);
    let (st, body) = call(&mut a, &mut h, Op::Depart, &Handle { id: sess }, &[]);
    assert_eq!(st, 0);
    let image: Image = get(&body);
    let words: Vec<u32> =
        Reader::new(&body[Image::SIZE..]).tokens(image.n_words).unwrap().iter().collect();
    let poll = Poll { session: sess, max_tokens: 1, timeout_ms: 0 };
    assert_eq!(call(&mut a, &mut h, Op::Poll, &poll, &[]).0, errno::ENOENT, "gone from the first");
    let mut b = Service::default();
    let model = open_model(&mut b, &mut h, kept[0].sha256);
    let arrive = Arrive { model, n_bytes: image.n_bytes, n_words: image.n_words };
    let mut changed = words.clone();
    changed[3] ^= 1 << 9;
    assert_ne!(call(&mut b, &mut h, Op::Arrive, &arrive, &[&changed]).0, 0, "a changed image");
    // Three bytes fewer: the bytes cut are in the padding of the last word,
    // which must be zero.
    let short = Arrive { n_bytes: image.n_bytes - 3, ..arrive };
    assert_eq!(call(&mut b, &mut h, Op::Arrive, &short, &[&words]).0, errno::EINVAL);
    let (_, st) = call(&mut b, &mut h, Op::Status, &EmptyBody, &[]);
    assert_eq!(get::<Status>(&st).sessions_alive, 0, "nothing opened by a refused image");
    let (st, body) = call(&mut b, &mut h, Op::Arrive, &arrive, &[&words]);
    assert_eq!(st, 0);
    let arrived: Arrived = get(&body);
    assert_ne!(arrived.request, 0, "it brought its request");
    let (moved, moved_receipt) = finished(&mut b, &mut h, arrived.session, arrived.request);
    assert_eq!(moved, stayed);
    assert_eq!(
        (moved_receipt.output_sha256, moved_receipt.input_sha256),
        (receipt.output_sha256, receipt.input_sha256)
    );
}

#[test]
fn an_image_past_the_reply_leaves_its_session() {
    let models = [open("qwen3")];
    let kept = kept(&models);
    let mut h = Tiny::new(&kept);
    let (mut a, _, sess) = started(&mut h, 1);
    let mut req = vec![0u8; 64];
    let n = write(&mut req, Frame::request(Op::Depart), &Handle { id: sess }, &[]).unwrap();
    let mut small = vec![0u8; 48];
    let len = a.handle(CALLER, &mut h, &req[..n], &mut small).unwrap();
    let reply = tide_abi::read(&small[..len]).unwrap();
    assert_eq!(reply.frame, Frame::reply(Op::Depart, errno::E2BIG));
    let poll = Poll { session: sess, max_tokens: 1, timeout_ms: 0 };
    assert_eq!(call(&mut a, &mut h, Op::Poll, &poll, &[]).0, 0, "the session stays");
}
