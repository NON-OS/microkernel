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
//! The service answers engine.tide frames as the ABI page says: a whole
//! request through bytes alone, and request ids unique across models.

use super::forward::open;
use super::service_wire::*;
use crate::host::Tiny;
use tide_abi::{token_digest, Body, EndState, Handle, Op, Poll, Receipt, Status, TokensReply};
use tide_engine::service::Service;

#[test]
fn a_request_through_bytes_alone() {
    let models = [open("qwen3"), open("qwen2")];
    let kept = kept(&models);
    let mut h = Tiny { kept: &kept, runners: Vec::new(), shelf: Default::default() };
    let mut svc = Service::default();
    let a = open_model(&mut svc, &mut h, kept[0].sha256);
    let b = open_model(&mut svc, &mut h, kept[1].sha256);
    let mut requests = Vec::new();
    for model in [a, b] {
        let (_, sess) = call(&mut svc, &mut h, Op::OpenSession, &session(model, 0, 0), &[]);
        let sess = get::<Handle>(&sess).id;
        let (st, req) = call(&mut svc, &mut h, Op::Submit, &submit(sess, 3), &[&[1, 2, 3]]);
        assert_eq!(st, 0);
        requests.push((sess, get::<Handle>(&req).id));
    }
    assert_ne!(requests[0].1, requests[1].1, "request ids are unique across models");
    while svc.busy() {
        svc.step(&mut h, 8).unwrap();
    }
    for (sess, req) in requests {
        let (_, body) = call(
            &mut svc,
            &mut h,
            Op::Poll,
            &Poll { session: sess, max_tokens: 64, timeout_ms: 0 },
            &[],
        );
        let reply: TokensReply = get(&body);
        let tokens: Vec<u32> = tide_abi::Reader::new(&body[TokensReply::SIZE..])
            .tokens(reply.n_tokens)
            .unwrap()
            .iter()
            .collect();
        assert_eq!(
            (reply.request, reply.state, tokens.len(), reply.position),
            (req, EndState::Length, 5, 3)
        );
        let (st, r) = call(&mut svc, &mut h, Op::Receipt, &Handle { id: req }, &[]);
        assert_eq!(st, 0);
        let receipt: Receipt = get(&r);
        assert_eq!(receipt.output_sha256, token_digest(tokens));
        assert_eq!(receipt.input_sha256, token_digest([1, 2, 3]));
    }
    let (_, st) = call(&mut svc, &mut h, Op::Status, &EmptyBody, &[]);
    let status: Status = get(&st);
    assert_eq!((status.models_open, status.sessions_alive, status.tokens), (2, 2, 10));
}
