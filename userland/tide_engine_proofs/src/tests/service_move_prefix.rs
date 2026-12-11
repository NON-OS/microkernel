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

//! depart and arrive over engine.tide for a session opened on a prefix:
//! it arrives in a service that never held the prefix, the prefix is run
//! there from the image, and the session makes the tokens and the receipt,
//! prefix included, that it makes when it stays.

use super::forward::open;
use super::service_wire::*;
use crate::host::Tiny;
use tide_abi::{Arrive, Arrived, Body, Handle, Image, KvBits, Op, OpenSession, Poll, Prefix};
use tide_abi::{PutPrefix, Reader, Receipt, Submit, TokensReply};
use tide_engine::service::Service;

/// Runs a service until idle; the tokens of `sess` and the receipt of `req`.
fn finished(svc: &mut Service, h: &mut Tiny, sess: u64, req: u64) -> (Vec<u32>, Receipt) {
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

/// The tokens and receipt of a session on a prefix of five tokens, asked
/// for eight tokens of three, moved after two waves when `moves`.
fn told(moves: bool) -> (Vec<u32>, Receipt) {
    let models = [open("qwen3")];
    let kept = kept(&models);
    let h = &mut Tiny::new(&kept);
    let mut a = Service::default();
    let model = open_model(&mut a, h, kept[0].sha256);
    let put = PutPrefix { model, n_tokens: 5 };
    let (st, body) = call(&mut a, h, Op::PutPrefix, &put, &[&[9, 8, 7, 6, 5]]);
    assert_eq!(st, 0);
    let prefix = get::<Prefix>(&body).id;
    let open = OpenSession { kv_bits: KvBits::Q4, prefix, ..session(model, 0, 0) };
    let sess = get::<Handle>(&call(&mut a, h, Op::OpenSession, &open, &[]).1).id;
    let ask = Submit { max_new: 8, ..submit(sess, 3) };
    let req = get::<Handle>(&call(&mut a, h, Op::Submit, &ask, &[&[1, 2, 3]]).1).id;
    if !moves {
        return finished(&mut a, h, sess, req);
    }
    a.step(h, 8).unwrap();
    a.step(h, 8).unwrap();
    let (st, body) = call(&mut a, h, Op::Depart, &Handle { id: sess }, &[]);
    assert_eq!(st, 0);
    let image: Image = get(&body);
    let words: Vec<u32> =
        Reader::new(&body[Image::SIZE..]).tokens(image.n_words).unwrap().iter().collect();
    let mut b = Service::default();
    let model = open_model(&mut b, h, kept[0].sha256);
    let arrive = Arrive { model, n_bytes: image.n_bytes, n_words: image.n_words };
    let (st, body) = call(&mut b, h, Op::Arrive, &arrive, &[&words]);
    assert_eq!(st, 0, "the prefix is run where it arrives");
    let arrived: Arrived = get(&body);
    finished(&mut b, h, arrived.session, arrived.request)
}

#[test]
fn a_session_on_a_prefix_moved_as_bytes_answers_as_where_it_stayed() {
    let stayed = told(false);
    assert_eq!(stayed.0.len(), 8);
    assert_ne!(stayed.1.prefix, [0; 32], "the receipt names the prefix");
    assert_eq!(told(true), stayed);
}
