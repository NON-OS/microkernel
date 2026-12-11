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
//! The gate side of the engine ABI: a request frame built, handed to
//! the service as the message of a client would be, and the reply read; and
//! the model the gate opens.

use crate::host::TideHost;
use alloc::vec;
use alloc::vec::Vec;
use tide_abi::{read, write, Body, Frame, Op, Reader, WireError, Writer, MAX_FRAME_BYTES};
use tide_abi::{ModelInfo, OpenModel};
use tide_engine::catalogue::{Entry, MODELS};
use tide_engine::service::Service;

/// A call with no body: status.
pub struct Nothing;

impl Body for Nothing {
    const SIZE: usize = 0;

    fn put(&self, _: &mut Writer) -> Result<(), WireError> {
        Ok(())
    }

    fn get(_: &mut Reader) -> Result<Self, WireError> {
        Ok(Nothing)
    }
}

/// The gate speaks as the caller of the service (OWN), which no IPC sender
/// is: no client names the sessions of the gate, and the service never takes
/// them for those of an exited process. Pid 0 is no live process in NONOS, so as
/// an ordinary caller every open_session would close the gate sessions
/// before it, their records with them (ENOENT at record).
const GATE: u32 = tide_engine::service::OWN;

/// The reply body bytes, or its errno: a frame the service would not
/// answer is EINVAL.
pub fn call<B: Body>(
    s: &mut Service,
    host: &mut TideHost,
    op: Op,
    body: &B,
    tails: &[&[u32]],
) -> Result<Vec<u8>, i32> {
    let (mut req, mut out) = (vec![0u8; MAX_FRAME_BYTES], vec![0u8; MAX_FRAME_BYTES]);
    let einval = tide_abi::errno::EINVAL;
    let n = write(&mut req, Frame::request(op), body, tails).map_err(|_| einval)?;
    let m = s.handle(GATE, host, &req[..n], &mut out).map_err(|_| einval)?;
    let msg = read(&out[..m]).map_err(|_| einval)?;
    match msg.frame.status {
        0 => Ok(out[Frame::SIZE..m].to_vec()),
        e => Err(e),
    }
}

/// The body of a reply as `B`.
pub fn body<B: Body>(bytes: &[u8]) -> Result<B, i32> {
    B::get(&mut Reader::new(bytes)).map_err(WireError::errno)
}

/// The models of the gate, smallest first.
const TIERS: [&str; 3] = ["qwen3-1.7b", "qwen3-4b", "qwen3-8b"];

/// The model set `tier`, opened whole, with no fitted model.
pub fn open_tier(
    host: &mut TideHost,
    s: &mut Service,
    tier: &str,
) -> Result<(&'static Entry, ModelInfo), (&'static str, i32)> {
    let entry =
        MODELS.iter().find(|e| e.tier == tier).ok_or(("catalogue", tide_abi::errno::ENOENT))?;
    let sha = entry.digest().ok_or(("catalogue", tide_abi::errno::EINVAL))?;
    let open =
        OpenModel { model_sha256: sha, fitted_sha256: [0; 32], adapter_sha256: [0; 32], flags: 0 };
    let info =
        call(s, host, Op::OpenModel, &open, &[]).and_then(|b| body(&b)).map_err(|e| ("open", e))?;
    Ok((entry, info))
}

/// The first of the models of the gate larger than `mem` MiB that opens: one
/// the disk does not carry answers ENOENT, and the next is tried.
pub fn open_larger(
    host: &mut TideHost,
    s: &mut Service,
    mem: u64,
) -> Result<(&'static Entry, ModelInfo), (&'static str, i32)> {
    let mut last = ("open", tide_abi::errno::ENOENT);
    for tier in TIERS {
        match MODELS.iter().find(|e| e.tier == tier) {
            Some(e) if e.bytes > mem << 20 => match open_tier(host, s, tier) {
                Ok(opened) => return Ok(opened),
                Err(e) => last = e,
            },
            _ => {}
        }
    }
    Err(last)
}
