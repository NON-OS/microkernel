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
//! The sequence of the gate through the service, as the service
//! caller (OWN) on a host where pid 0 is no live process, as in NONOS:
//! several sessions submitted together, every wave run, then each request
//! record taken and re-run in turn. Every record must be there and re-run
//! to a match; as those of an exited process, each open_session closed the ones
//! before it and the record failed with ENOENT.

use super::forward::open;
use super::service_wire::*;
use crate::host::Tiny;
use tide_abi::{Body, Handle, Op, Reader, RecordHead, ReplayCall, ReplayVerdict};
use tide_engine::service::{Service, OWN};

#[test]
fn every_session_s_record_is_there_after_the_waves_and_its_replays() {
    let models = [open("qwen3")];
    let kept = kept(&models);
    let mut h = Tiny::new(&kept);
    let mut svc = Service::default();
    let open = tide_abi::OpenModel {
        model_sha256: kept[0].sha256,
        fitted_sha256: [0; 32],
        adapter_sha256: [0; 32],
        flags: 0,
    };
    let (_, info) = call_as(OWN, &mut svc, &mut h, Op::OpenModel, &open, &[]);
    let model = get::<tide_abi::ModelInfo>(&info).handle;
    h.dead.push(0);
    let requests: Vec<u64> = (0..4u32)
        .map(|i| {
            let (_, sess) =
                call_as(OWN, &mut svc, &mut h, Op::OpenSession, &session(model, 0, 0), &[]);
            let sess = get::<Handle>(&sess).id;
            let prompt = [1 + i, 2 + i, 3 + i];
            let (_, req) = call_as(OWN, &mut svc, &mut h, Op::Submit, &submit(sess, 3), &[&prompt]);
            get::<Handle>(&req).id
        })
        .collect();
    while svc.busy() {
        svc.step(&mut h, 4).unwrap();
    }
    for (k, req) in requests.iter().enumerate() {
        let (status, body) = call_as(OWN, &mut svc, &mut h, Op::Record, &Handle { id: *req }, &[]);
        assert_eq!(status, 0, "record of request {k}");
        let mut r = Reader::new(&body);
        let head = RecordHead::get(&mut r).unwrap();
        let context: Vec<u32> = r.tokens(head.n_context).unwrap().iter().collect();
        let output: Vec<u32> = r.tokens(head.receipt.n_output).unwrap().iter().collect();
        let jury = ReplayCall { model: model as u64, head };
        let (status, body) =
            call_as(OWN, &mut svc, &mut h, Op::Replay, &jury, &[&context, &output]);
        assert_eq!(status, 0, "replay of request {k}");
        assert!(get::<ReplayVerdict>(&body).matched, "request {k}");
    }
}
