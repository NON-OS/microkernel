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
//! Talking to the service in frames, for the service proofs.

use super::forward::Open;
use crate::host::{Kept, Tiny};
use tide_abi::{
    read, write, Body, Frame, KvBits, Mode, ModelInfo, Op, OpenModel, OpenSession, Priority, Submit,
};
use tide_engine::model::Resident as Whole;
use tide_engine::service::Service;

pub fn kept(models: &[Open]) -> Vec<Kept<'_>> {
    models
        .iter()
        .map(|o| Kept {
            store: Whole { file: &o.file },
            cfg: o.cfg,
            refs: o.refs.clone(),
            sha256: nonos_hash::sha256(&o.file),
        })
        .collect()
}

/// The caller every proof speaks as unless it names another.
pub const CALLER: u32 = 40;

/// Sends one request as `CALLER` and returns the reply status and body.
pub fn call<B: Body>(
    s: &mut Service,
    h: &mut Tiny,
    op: Op,
    body: &B,
    tails: &[&[u32]],
) -> (i32, Vec<u8>) {
    call_as(CALLER, s, h, op, body, tails)
}

/// As `call`, from the process `caller`.
pub fn call_as<B: Body>(
    caller: u32,
    s: &mut Service,
    h: &mut Tiny,
    op: Op,
    body: &B,
    tails: &[&[u32]],
) -> (i32, Vec<u8>) {
    let mut req = vec![0u8; 4096];
    let n = write(&mut req, Frame::request(op), body, tails).unwrap();
    let mut out = vec![0u8; 1 << 20];
    let m = s.handle(caller, h, &req[..n], &mut out).unwrap();
    let msg = read(&out[..m]).unwrap();
    assert_eq!((msg.frame.op, msg.frame.reply), (op, true));
    (msg.frame.status, out[Frame::SIZE..m].to_vec())
}

pub fn get<B: Body>(bytes: &[u8]) -> B {
    B::get(&mut tide_abi::Reader::new(bytes)).unwrap()
}

pub fn session(model: u32, draft: u32, draft_k: u32) -> OpenSession {
    OpenSession {
        model,
        draft,
        priority: Priority::Wave,
        mode: Mode::Deterministic,
        seed: 4,
        kv_bits: KvBits::Q8,
        draft_k,
        prefix: [0; 32],
    }
}

pub fn submit(session: u64, n: u32) -> Submit {
    Submit {
        session,
        max_new: 5,
        n_input: n,
        n_stop: 0,
        temperature_16: 0,
        top_k: 0,
        top_p_16: 1 << 16,
    }
}

pub fn open_model(s: &mut Service, h: &mut Tiny, sha: [u8; 32]) -> u32 {
    let (st, body) = call(
        s,
        h,
        Op::OpenModel,
        &OpenModel { model_sha256: sha, fitted_sha256: [0; 32], adapter_sha256: [0; 32], flags: 0 },
        &[],
    );
    assert_eq!(st, 0);
    get::<ModelInfo>(&body).handle
}

/// status takes no body.
pub struct EmptyBody;

impl Body for EmptyBody {
    const SIZE: usize = 0;
    fn put(&self, _w: &mut tide_abi::Writer) -> Result<(), tide_abi::WireError> {
        Ok(())
    }
    fn get(_r: &mut tide_abi::Reader) -> Result<Self, tide_abi::WireError> {
        Ok(EmptyBody)
    }
}
