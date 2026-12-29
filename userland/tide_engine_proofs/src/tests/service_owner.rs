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
//! A session is that of its opener, and a model is that of its opener:
//! every call that names one, or a request of a session, from another
//! process is refused as for one that does not exist, so trying ids and
//! handles learns nothing, and what was named is left as it was.

use super::forward::open;
use super::service_wire::*;
use crate::host::Tiny;
use tide_abi::{
    errno, Arrive, Handle, Ids, ModelInfo, Op, OpenModel, OpenSession, Poll, PutPrefix, Status,
    Submit, Text,
};
use tide_engine::service::Service;
use tide_engine::service::OWN;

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
    let theirs = open_as(OTHER, &mut svc, &mut h, kept[0].sha256);
    h.dead.push(CALLER);
    let (status, _) =
        call_as(OTHER, &mut svc, &mut h, Op::OpenSession, &session(theirs, 0, 0), &[]);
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

fn open_as(who: u32, s: &mut Service, h: &mut Tiny, sha: [u8; 32]) -> u32 {
    let open =
        OpenModel { model_sha256: sha, fitted_sha256: [0; 32], adapter_sha256: [0; 32], flags: 0 };
    let (st, body) = call_as(who, s, h, Op::OpenModel, &open, &[]);
    assert_eq!(st, 0);
    get::<ModelInfo>(&body).handle
}

fn models_open(s: &mut Service, h: &mut Tiny) -> u32 {
    let (_, status) = call(s, h, Op::Status, &EmptyBody, &[]);
    get::<Status>(&status).models_open
}

#[test]
fn a_model_is_closed_by_its_opener_alone() {
    let models = [open("qwen3")];
    let kept = kept(&models);
    let mut h = Tiny::new(&kept);
    let mut svc = Service::default();
    let model = open_model(&mut svc, &mut h, kept[0].sha256);
    let close = Handle { id: u64::from(model) };
    assert_eq!(call_as(OTHER, &mut svc, &mut h, Op::CloseModel, &close, &[]).0, errno::ENOENT);
    assert_eq!(models_open(&mut svc, &mut h), 1, "another process changes nothing");
    assert_eq!(call(&mut svc, &mut h, Op::CloseModel, &close, &[]).0, 0);
    assert_eq!(models_open(&mut svc, &mut h), 0);
}

#[test]
fn the_models_of_an_opener_that_exited_are_closed_at_the_next_open() {
    // A process opens a model and is stopped before it closes it: the next
    // open finds the room it took free again.
    let models = [open("qwen3")];
    let kept = kept(&models);
    let mut h = Tiny::new(&kept);
    let mut svc = Service::default();
    open_model(&mut svc, &mut h, kept[0].sha256);
    let own = open_as(OWN, &mut svc, &mut h, kept[0].sha256);
    assert_eq!(models_open(&mut svc, &mut h), 2);
    h.dead.push(CALLER);
    let next = open_as(OTHER, &mut svc, &mut h, kept[0].sha256);
    h.dead.clear();
    assert_eq!(models_open(&mut svc, &mut h), 2, "the dead one is gone, the service keeps its own");
    let keep = Handle { id: u64::from(own) };
    assert_eq!(call_as(OWN, &mut svc, &mut h, Op::CloseModel, &keep, &[]).0, 0);
    let next = Handle { id: u64::from(next) };
    assert_eq!(call_as(OTHER, &mut svc, &mut h, Op::CloseModel, &next, &[]).0, 0);
}

#[test]
fn a_model_is_used_by_its_opener_alone() {
    // Every call that names a model, from a process that did not open it,
    // is answered as for a model that is not open, and leaves nothing on it.
    let models = [open("qwen3")];
    let kept = kept(&models);
    let mut h = Tiny::new(&kept);
    let mut svc = Service::default();
    let model = open_model(&mut svc, &mut h, kept[0].sha256);
    let theirs = open_as(OTHER, &mut svc, &mut h, kept[0].sha256);
    let s = &mut svc;
    assert_eq!(
        call_as(OTHER, s, &mut h, Op::OpenSession, &session(model, 0, 0), &[]).0,
        errno::ENOENT
    );
    assert_eq!(call_as(OTHER, s, &mut h, Op::OpenSession, &session(theirs, 0, 0), &[]).0, 0);
    let (_, status) = call(s, &mut h, Op::Status, &EmptyBody, &[]);
    assert_eq!(get::<Status>(&status).sessions_alive, 1, "only the session on its own model");
    let both = OpenSession { draft: model, draft_k: 2, ..session(theirs, 0, 0) };
    assert_eq!(
        call_as(OTHER, s, &mut h, Op::OpenSession, &both, &[]).0,
        errno::ENOENT,
        "a draft too"
    );
    let prefix = PutPrefix { model, n_tokens: 2 };
    assert_eq!(call_as(OTHER, s, &mut h, Op::PutPrefix, &prefix, &[&[1, 2]]).0, errno::ENOENT);
    let text = Text { model, chat: 0, n_bytes: 2 };
    assert_eq!(
        call_as(OTHER, s, &mut h, Op::Tokenize, &text, &[&[u32::from_le_bytes(*b"hi\0\0")]]).0,
        errno::ENOENT
    );
    let ids = Ids { model, n_tokens: 1 };
    assert_eq!(call_as(OTHER, s, &mut h, Op::Detokenize, &ids, &[&[1]]).0, errno::ENOENT);
    let arrive = Arrive { model, n_bytes: 4, n_words: 1 };
    assert_eq!(call_as(OTHER, s, &mut h, Op::Arrive, &arrive, &[&[0]]).0, errno::ENOENT);
    let theirs_arrive = Arrive { model: theirs, ..arrive };
    assert_ne!(
        call_as(OTHER, s, &mut h, Op::Arrive, &theirs_arrive, &[&[0]]).0,
        errno::ENOENT,
        "it reads its own"
    );
    let (_, status) = call(s, &mut h, Op::Status, &EmptyBody, &[]);
    assert_eq!(
        get::<Status>(&status).sessions_alive,
        1,
        "nothing was opened on the model of another"
    );
    assert_eq!(
        call(s, &mut h, Op::OpenSession, &session(model, 0, 0), &[]).0,
        0,
        "its opener still can"
    );
}

#[test]
fn a_model_of_a_dead_opener_goes_though_another_process_asked_for_it() {
    let models = [open("qwen3")];
    let kept = kept(&models);
    let mut h = Tiny::new(&kept);
    let mut svc = Service::default();
    let model = open_model(&mut svc, &mut h, kept[0].sha256);
    let (st, _) = call_as(OTHER, &mut svc, &mut h, Op::OpenSession, &session(model, 0, 0), &[]);
    assert_eq!(st, errno::ENOENT, "no session of another holds it");
    h.dead.push(CALLER);
    open_as(OTHER + 1, &mut svc, &mut h, kept[0].sha256);
    assert_eq!(models_open(&mut svc, &mut h), 1, "it went at the next open");
}
