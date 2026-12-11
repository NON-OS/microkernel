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
//! The call of the jury through the bytes of the service: the record of a request re-runs
//! on its model to a match; one whose output was changed at a token, its
//! digests made to agree, diverges at that token; a record of another
//! model, or whose streams are not the ones it names, is refused. Each
//! re-run, and each wave, leaves its record in the event log.

use super::forward::open;
use super::service_wire::*;
use crate::host::Tiny;
use tide_abi::{
    errno, token_digest, Body, Handle, Op, Reader, RecordHead, ReplayCall, ReplayVerdict,
};
use tide_engine::engine::events::{REPLAY_KIND, WAVE_KIND};
use tide_engine::service::Service;

/// The record of a finished request, as the service gives it.
fn recorded(svc: &mut Service, h: &mut Tiny, model: u32) -> (RecordHead, Vec<u32>, Vec<u32>) {
    let (_, sess) = call(svc, h, Op::OpenSession, &session(model, 0, 0), &[]);
    let sess = get::<Handle>(&sess).id;
    let (_, req) = call(svc, h, Op::Submit, &submit(sess, 3), &[&[1, 2, 3]]);
    let req = get::<Handle>(&req).id;
    while svc.busy() {
        svc.step(h, 8).unwrap();
    }
    let (_, body) = call(svc, h, Op::Record, &Handle { id: req }, &[]);
    let mut r = Reader::new(&body);
    let head = RecordHead::get(&mut r).unwrap();
    let context = r.tokens(head.n_context).unwrap().iter().collect();
    let output = r.tokens(head.receipt.n_output).unwrap().iter().collect();
    (head, context, output)
}

#[test]
fn records_re_run_through_the_service() {
    let models = [open("qwen3"), open("llama")];
    let kept = kept(&models);
    let mut h = Tiny::new(&kept);
    let mut svc = Service::default();
    let (qwen, llama) = (
        open_model(&mut svc, &mut h, kept[0].sha256),
        open_model(&mut svc, &mut h, kept[1].sha256),
    );
    let (head, context, output) = recorded(&mut svc, &mut h, qwen);
    let waves = h.events.iter().filter(|e| e.0 == WAVE_KIND).count();
    assert!(waves >= 2, "a wave record per wave: {waves}");
    let ask = |svc: &mut Service, h: &mut Tiny, model: u32, head: RecordHead, out: &[u32]| {
        let (status, body) =
            call(svc, h, Op::Replay, &ReplayCall { model: model as u64, head }, &[&context, out]);
        (status, (status == 0).then(|| get::<ReplayVerdict>(&body)))
    };
    let n = output.len() as u32;
    let matched = ReplayVerdict { matched: true, first_diverging: n, tokens: n };
    assert_eq!(ask(&mut svc, &mut h, qwen, head, &output), (0, Some(matched)));
    let mut forged = output.clone();
    forged[3] = (forged[3] + 1) % 64;
    let mut forged_head = head;
    forged_head.receipt.output_sha256 = token_digest(forged.iter().copied());
    let diverged = ReplayVerdict { matched: false, first_diverging: 3, tokens: n };
    assert_eq!(ask(&mut svc, &mut h, qwen, forged_head, &forged), (0, Some(diverged)));
    assert_eq!(ask(&mut svc, &mut h, qwen, head, &forged).0, errno::EINVAL, "streams");
    assert_eq!(ask(&mut svc, &mut h, llama, head, &output).0, errno::EINVAL, "another model");
    assert_eq!(ask(&mut svc, &mut h, 99, head, &output).0, errno::ENOENT, "no such model");
    let replays: Vec<&Vec<u8>> =
        h.events.iter().filter(|e| e.0 == REPLAY_KIND).map(|e| &e.2).collect();
    assert_eq!(replays.len(), 2, "one record per re-run that ran");
    assert_eq!(&replays[0][..32], &head.digest());
    assert_eq!((replays[0][44], replays[1][44]), (1, 0), "matched, then not");
    assert_eq!(u32::from_le_bytes(replays[1][45..49].try_into().unwrap()), 3);
}
