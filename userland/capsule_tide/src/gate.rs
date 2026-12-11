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
//! The Tide gate on a booted development image, built with the `gate`
//! feature only. At start the capsule drives its own service through the
//! the bytes of engine ABI, as a client would: it opens the smallest Qwen3 the
//! signed set names that is larger than the memory of this machine allows it
//! to hold, runs four deterministic sessions through the waves, takes each
//! request inference record and re-runs it (`replay`), and writes on the
//! kernel log what the gate measures: the model against the memory, the
//! tokens per wave, and the determinism rate. Then it serves as always.

use crate::gate_call::{body, call, Nothing};
use crate::host::TideHost;
use crate::stats::note;
use alloc::format;
use alloc::vec::Vec;
use tide_abi::{
    Handle, KvBits, Mode, ModelInfo, Op, OpenModel, OpenSession, Priority, RecordHead, ReplayCall,
    ReplayVerdict, Status, Submit,
};
use tide_engine::catalogue::MODELS;
use tide_engine::service::Service;

const TIER: &str = "qwen3-1.7b";
/// The tokens of Qwen3 for four prompts (tide-tok on the Qwen3 vocabulary).
const PROMPTS: [&[u32]; 4] = [
    &[785, 6722, 315, 9625, 374],
    &[7985, 264, 6386, 38242, 911, 279, 9396, 13],
    &[17, 488, 220, 17, 284],
    &[750, 15801, 1445, 1648],
];
const TOKENS: u32 = 8;

pub fn run(host: &mut TideHost, s: &mut Service) {
    if let Err((step, e)) = measure(host, s) {
        note(format!("[TIDE-GATE] failed at {step}: errno {e}\n").as_bytes());
    }
}

fn measure(host: &mut TideHost, s: &mut Service) -> Result<(), (&'static str, i32)> {
    let entry = MODELS.iter().find(|e| e.tier == TIER).ok_or(("catalogue", -2))?;
    let sha = entry.digest().ok_or(("catalogue", -22))?;
    let open =
        OpenModel { model_sha256: sha, fitted_sha256: [0; 32], adapter_sha256: [0; 32], flags: 0 };
    let info: ModelInfo =
        call(s, host, Op::OpenModel, &open, &[]).and_then(|b| body(&b)).map_err(|e| ("open", e))?;
    let mem = crate::memory::stat().map_or(0, |h| h.mem_total_kb / 1024);
    note(
        format!(
            "[TIDE-GATE] {TIER}: {} bytes, machine memory {mem} MiB, streamed {}\n",
            entry.bytes, info.streamed
        )
        .as_bytes(),
    );
    let mut requests = Vec::new();
    for (i, prompt) in PROMPTS.iter().enumerate() {
        let spec = OpenSession {
            model: info.handle,
            draft: 0,
            priority: Priority::Wave,
            mode: Mode::Deterministic,
            seed: i as u64 + 1,
            kv_bits: KvBits::Q8,
            draft_k: 0,
            prefix: [0; 32],
        };
        let sess: Handle = call(s, host, Op::OpenSession, &spec, &[])
            .and_then(|b| body(&b))
            .map_err(|e| ("session", e))?;
        let ask = Submit {
            session: sess.id,
            max_new: TOKENS,
            n_input: prompt.len() as u32,
            n_stop: 0,
            temperature_16: 45_875,
            top_k: 40,
            top_p_16: 58_982,
        };
        let req: Handle = call(s, host, Op::Submit, &ask, &[prompt, &[]])
            .and_then(|b| body(&b))
            .map_err(|e| ("submit", e))?;
        requests.push(req);
    }
    let status = |s: &mut Service, host: &mut TideHost| -> Result<Status, (&'static str, i32)> {
        call(s, host, Op::Status, &Nothing, &[]).and_then(|b| body(&b)).map_err(|e| ("status", e))
    };
    let before = status(s, host)?;
    while s.busy() {
        s.step(host, PROMPTS.len()).map_err(|_| ("wave", -5))?;
    }
    let after = status(s, host)?;
    let (waves, tokens) = (after.waves - before.waves, after.tokens - before.tokens);
    let per = (tokens * 100).checked_div(waves).unwrap_or(0);
    note(
        format!(
            "[TIDE-GATE] {} sessions, {waves} waves, {tokens} tokens, {}.{:02} tokens per wave\n",
            PROMPTS.len(),
            per / 100,
            per % 100
        )
        .as_bytes(),
    );
    let mut matched = 0;
    for req in &requests {
        let rec = call(s, host, Op::Record, req, &[]).map_err(|e| ("record", e))?;
        let mut r = tide_abi::Reader::new(&rec);
        let head: RecordHead = tide_abi::Body::get(&mut r).map_err(|e| ("record", e.errno()))?;
        let context: Vec<u32> =
            r.tokens(head.n_context).map_err(|e| ("record", e.errno()))?.iter().collect();
        let output: Vec<u32> =
            r.tokens(head.receipt.n_output).map_err(|e| ("record", e.errno()))?.iter().collect();
        let jury = ReplayCall { model: info.handle as u64, head };
        let v: ReplayVerdict = call(s, host, Op::Replay, &jury, &[&context, &output])
            .and_then(|b| body(&b))
            .map_err(|e| ("replay", e))?;
        matched += v.matched as usize;
        let d = head.digest();
        note(format!("[TIDE-GATE] record {:02x}{:02x}{:02x}{:02x}: {} tokens, matched {}, first diverging {}\n", d[0], d[1], d[2], d[3], v.tokens, v.matched, v.first_diverging).as_bytes());
    }
    note(
        format!(
            "[TIDE-GATE] determinism rate {matched} of {} records re-ran byte for byte\n",
            requests.len()
        )
        .as_bytes(),
    );
    Ok(())
}
