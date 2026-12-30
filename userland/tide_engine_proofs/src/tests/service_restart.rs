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
//! engine.tide started again: every handle and session the engine that
//! ended gave is refused with ESRCH, never answered by the engine that
//! answers now, though the numbers it gives would be the same.

use super::forward::open;
use super::service_wire::*;
use crate::host::Tiny;
use tide_abi::{errno, Handle, Op, Poll};
use tide_engine::service::Service;

#[test]
fn what_an_engine_that_ended_gave_is_refused_by_the_next_start() {
    let models = [open("qwen3")];
    let kept = kept(&models);
    let mut h = Tiny::new(&kept);
    let mut ended = Service::started(0x4241);
    let model = open_model(&mut ended, &mut h, kept[0].sha256);
    let (_, sess) = call(&mut ended, &mut h, Op::OpenSession, &session(model, 0, 0), &[]);
    let sess = get::<Handle>(&sess).id;
    let (_, asked) = call(&mut ended, &mut h, Op::Submit, &submit(sess, 1), &[&[1]]);
    let asked = Handle { id: get::<Handle>(&asked).id };
    // The same caller opens the same model on the engine started again.
    let mut now = Service::started(0x4242);
    let again = open_model(&mut now, &mut h, kept[0].sha256);
    let (_, fresh) = call(&mut now, &mut h, Op::OpenSession, &session(again, 0, 0), &[]);
    let fresh = get::<Handle>(&fresh).id;
    assert_eq!((again & 0xffff, fresh & 0xffff_ffff), (model & 0xffff, sess & 0xffff_ffff));
    assert_eq!((again >> 16, fresh >> 32), (0x4242, 0x4242), "each named by its start");
    let s = &mut now;
    assert_eq!(call(s, &mut h, Op::OpenSession, &session(model, 0, 0), &[]).0, errno::ESRCH);
    assert_eq!(call(s, &mut h, Op::Submit, &submit(sess, 1), &[&[1]]).0, errno::ESRCH);
    let poll = Poll { session: sess, max_tokens: 4, timeout_ms: 0 };
    assert_eq!(call(s, &mut h, Op::Poll, &poll, &[]).0, errno::ESRCH);
    for op in [Op::Cancel, Op::Hibernate, Op::Resume, Op::CloseSession] {
        assert_eq!(call(s, &mut h, op, &Handle { id: sess }, &[]).0, errno::ESRCH, "{op:?}");
    }
    for op in [Op::Receipt, Op::Record] {
        assert_eq!(call(s, &mut h, op, &asked, &[]).0, errno::ESRCH, "{op:?}");
    }
    let old = Handle { id: u64::from(model) };
    assert_eq!(call(s, &mut h, Op::CloseModel, &old, &[]).0, errno::ESRCH);
    // A number of this start that names nothing is still ENOENT.
    let none = Handle { id: fresh + 1 };
    assert_eq!(call(s, &mut h, Op::CloseSession, &none, &[]).0, errno::ENOENT);
    // What the engine of now gave is untouched, its requests with it.
    let (status, mine) = call(s, &mut h, Op::Submit, &submit(fresh, 1), &[&[1]]);
    assert_eq!(status, 0);
    while s.busy() {
        s.step(&mut h, 8).unwrap();
    }
    let mine = Handle { id: get::<Handle>(&mine).id };
    assert_eq!(call(s, &mut h, Op::Receipt, &mine, &[]).0, 0);
    assert_eq!(call(s, &mut h, Op::Cancel, &Handle { id: fresh }, &[]).0, 0);
    assert_eq!(call(s, &mut h, Op::CloseSession, &Handle { id: fresh }, &[]).0, 0);
    let mine = Handle { id: u64::from(again) };
    assert_eq!(call(s, &mut h, Op::CloseModel, &mine, &[]).0, 0);
}
