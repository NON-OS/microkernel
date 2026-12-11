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
//! Every refusal the ABI page names, through frames.

use super::forward::open;
use super::service_wire::*;
use crate::host::Tiny;
use tide_abi::{errno, read, write, Frame, Handle, Op, OpenModel, Poll};
use tide_engine::service::Service;

#[test]
fn refusals() {
    let models = [open("qwen3")];
    let kept = kept(&models);
    let mut h = Tiny { kept: &kept, runners: Vec::new(), shelf: Default::default() };
    let mut svc = Service::default();
    let bad = OpenModel {
        model_sha256: [9; 32],
        fitted_sha256: [0; 32],
        adapter_sha256: [0; 32],
        flags: 0,
    };
    assert_eq!(
        call(&mut svc, &mut h, Op::OpenModel, &bad, &[]).0,
        errno::EACCES,
        "a digest no catalogue pins"
    );
    let a = open_model(&mut svc, &mut h, kept[0].sha256);
    assert_eq!(
        call(&mut svc, &mut h, Op::Poll, &Poll { session: 77, max_tokens: 1, timeout_ms: 0 }, &[])
            .0,
        errno::ENOENT
    );
    let (_, sess) = call(&mut svc, &mut h, Op::OpenSession, &session(a, 0, 0), &[]);
    let sess = get::<Handle>(&sess).id;
    assert_eq!(
        call(&mut svc, &mut h, Op::CloseModel, &Handle { id: a as u64 }, &[]).0,
        errno::EBUSY,
        "a model with sessions"
    );
    assert_eq!(
        call(&mut svc, &mut h, Op::Submit, &submit(sess, 1), &[&[64]]).0,
        errno::EINVAL,
        "a token past the vocabulary"
    );
    assert_eq!(call(&mut svc, &mut h, Op::Submit, &submit(sess, 1), &[&[1]]).0, 0);
    assert_eq!(
        call(&mut svc, &mut h, Op::Submit, &submit(sess, 1), &[&[1]]).0,
        errno::EBUSY,
        "one request at a time"
    );
    let mut req = vec![0u8; 64];
    let n = write(&mut req, Frame::request(Op::Cancel), &Handle { id: sess }, &[]).unwrap();
    req[n] = 7;
    let mut out = vec![0u8; 64];
    let m = svc.handle(&mut h, &req[..n + 4], &mut out).unwrap();
    assert_eq!(read(&out[..m]).unwrap().frame.status, errno::EINVAL, "bytes after the body");
    req[6] = 99;
    assert_eq!(read(&req[..n]).err(), Some(tide_abi::WireError::UnknownOp));
    assert_eq!(
        svc.handle(&mut h, &req[..n], &mut out).err(),
        Some(tide_abi::WireError::UnknownOp),
        "no op to echo"
    );
    assert_eq!(call(&mut svc, &mut h, Op::CloseSession, &Handle { id: sess }, &[]).0, 0);
    assert_eq!(call(&mut svc, &mut h, Op::CloseModel, &Handle { id: a as u64 }, &[]).0, 0);
}
