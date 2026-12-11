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
//! The inference record of a finished request through the service: it comes back
//! as the ABI lays it out.

use super::forward::open;
use super::service_wire::*;
use crate::host::Tiny;
use tide_abi::{Handle, Op, Reader, RecordHead};
use tide_engine::service::Service;

#[test]
fn record_through_the_service() {
    let models = [open("qwen3")];
    let kept = kept(&models);
    let mut h = Tiny::new(&kept);
    let mut svc = Service::default();
    let model = open_model(&mut svc, &mut h, kept[0].sha256);
    let (_, sess) = call(&mut svc, &mut h, Op::OpenSession, &session(model, 0, 0), &[]);
    let sess = get::<Handle>(&sess).id;
    let (_, req) = call(&mut svc, &mut h, Op::Submit, &submit(sess, 3), &[&[1, 2, 3]]);
    let req = get::<Handle>(&req).id;
    while svc.busy() {
        svc.step(&mut h, 8).unwrap();
    }
    let (status, body) = call(&mut svc, &mut h, Op::Record, &Handle { id: req }, &[]);
    assert_eq!(status, 0);
    let mut r = Reader::new(&body);
    let head: RecordHead = tide_abi::Body::get(&mut r).unwrap();
    let context: Vec<u32> = r.tokens(head.n_context).unwrap().iter().collect();
    let output: Vec<u32> = r.tokens(head.receipt.n_output).unwrap().iter().collect();
    r.finish().unwrap();
    assert_eq!(context, [1, 2, 3]);
    assert!(head.holds(&context, &output));
    let (_, receipt) = call(&mut svc, &mut h, Op::Receipt, &Handle { id: req }, &[]);
    assert_eq!(get::<tide_abi::Receipt>(&receipt), head.receipt);
    let (missing, _) = call(&mut svc, &mut h, Op::Record, &Handle { id: req + 1 }, &[]);
    assert_eq!(missing, tide_abi::errno::ENOENT);
}
