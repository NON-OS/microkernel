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
//! A session is that of its opener: every call that names it, or a request of
//! it, from another process is refused as a session that does not exist,
//! so trying ids learns nothing, and the session is left as it was.

use super::forward::open;
use super::service_wire::*;
use crate::host::Tiny;
use tide_abi::{errno, Handle, Op, Poll, Status, Submit};
use tide_engine::service::Service;

const OTHER: u32 = CALLER + 1;

#[test]
fn another_process_cannot_touch_a_session_it_did_not_open() {
    let models = [open("qwen3")];
    let kept = kept(&models);
    let mut h = Tiny::new(&kept);
    let mut svc = Service::default();
    let model = open_model(&mut svc, &mut h, kept[0].sha256);
    let (_, sess) = call(&mut svc, &mut h, Op::OpenSession, &session(model, 0, 0), &[]);
    let sess = get::<Handle>(&sess).id;
    let poll = Poll { session: sess, max_tokens: 4, timeout_ms: 0 };
    let s = &mut svc;
    assert_eq!(call_as(OTHER, s, &mut h, Op::Submit, &submit(sess, 1), &[&[1]]).0, errno::ENOENT);
    assert_eq!(call_as(OTHER, s, &mut h, Op::Poll, &poll, &[]).0, errno::ENOENT);
    for op in [Op::Cancel, Op::Hibernate, Op::Resume, Op::CloseSession] {
        let refused = call_as(OTHER, s, &mut h, op, &Handle { id: sess }, &[]).0;
        assert_eq!(refused, errno::ENOENT, "{op:?}");
    }
    let (status, req) = call(s, &mut h, Op::Submit, &submit(sess, 3), &[&[1, 2, 3]]);
    assert_eq!(status, 0, "the opener's session is untouched");
    let req = get::<Handle>(&req).id;
    while s.busy() {
        s.step(&mut h, 8).unwrap();
    }
    assert!(!s.would_wait(OTHER, sess) && !s.would_wait(CALLER, sess));
    let record = Handle { id: req };
    assert_eq!(call_as(OTHER, s, &mut h, Op::Record, &record, &[]).0, errno::ENOENT);
    assert_eq!(call(s, &mut h, Op::Record, &record, &[]).0, 0);
    assert_eq!(call(s, &mut h, Op::Poll, &poll, &[]).0, 0);
    assert_eq!(call(s, &mut h, Op::CloseSession, &Handle { id: sess }, &[]).0, 0);
}

#[test]
fn a_dead_owner_s_sessions_go_before_its_pid_is_given_again() {
    // A process exits with a session open. The next open_session reaps it,
    // so a later process the kernel hands the same pid finds nothing.
    let models = [open("qwen3")];
    let kept = kept(&models);
    let mut h = Tiny::new(&kept);
    let mut svc = Service::default();
    let model = open_model(&mut svc, &mut h, kept[0].sha256);
    let (_, sess) = call(&mut svc, &mut h, Op::OpenSession, &session(model, 0, 0), &[]);
    let sess = get::<Handle>(&sess).id;
    h.dead.push(CALLER);
    let (status, _) = call_as(OTHER, &mut svc, &mut h, Op::OpenSession, &session(model, 0, 0), &[]);
    assert_eq!(status, 0);
    h.dead.clear();
    let (_, status) = call(&mut svc, &mut h, Op::Status, &EmptyBody, &[]);
    assert_eq!(get::<Status>(&status).sessions_alive, 1, "the dead owner's cache is freed");
    let reused = call(&mut svc, &mut h, Op::CloseSession, &Handle { id: sess }, &[]).0;
    assert_eq!(reused, errno::ENOENT, "a new process with the dead one's pid");
}

#[test]
fn the_request_of_a_dead_owner_stops_at_the_next_wave() {
    // A process is stopped while its request runs, with nobody left to
    // cancel it: the next wave closes its session, and the engine goes idle
    // without making the rest of its tokens.
    let models = [open("qwen3")];
    let kept = kept(&models);
    let mut h = Tiny::new(&kept);
    let mut svc = Service::default();
    let model = open_model(&mut svc, &mut h, kept[0].sha256);
    let (_, sess) = call(&mut svc, &mut h, Op::OpenSession, &session(model, 0, 0), &[]);
    let sess = get::<Handle>(&sess).id;
    let long = Submit { max_new: 24, ..submit(sess, 3) };
    assert_eq!(call(&mut svc, &mut h, Op::Submit, &long, &[&[1, 2, 3]]).0, 0);
    svc.step(&mut h, 8).unwrap();
    assert!(svc.busy(), "the request runs while its owner lives");
    h.dead.push(CALLER);
    let made = svc.step(&mut h, 8).unwrap();
    assert_eq!(made, 0, "no token is made for a dead owner");
    assert!(!svc.busy());
    h.dead.clear();
    let (_, status) = call(&mut svc, &mut h, Op::Status, &EmptyBody, &[]);
    assert_eq!(get::<Status>(&status).sessions_alive, 0, "its cache is freed");
}
