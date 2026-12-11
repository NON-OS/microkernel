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
//! What the gate runs on a model it opened: deterministic sessions through
//! the waves, the inference record of each request taken and re-run
//! (`gate_replay`), and on the kernel log, each line naming the model, the
//! tokens per wave, the pass wall time and every session tokens per
//! second together, and the determinism rate.

use crate::gate_call::{body, call, Nothing};
use crate::host::TideHost;
use crate::stats::note;
use alloc::format;
use alloc::vec::Vec;
use tide_abi::{Handle, KvBits, Mode, ModelInfo, Op, OpenSession, Priority, Status, Submit};
use tide_engine::service::{Host, Service};

/// Qwen tokens for four prompts (tide-tok on the vocabulary Qwen2.5 and
/// Qwen3 share).
const PROMPTS: [&[u32]; 4] = [
    &[785, 6722, 315, 9625, 374],
    &[7985, 264, 6386, 38242, 911, 279, 9396, 13],
    &[17, 488, 220, 17, 284],
    &[750, 15801, 1445, 1648],
];
const TOKENS: u32 = 8;

/// `count` sessions on the model, the prompts in turn, each its own seed,
/// all riding the same waves, and the record of every request re-run (R7).
pub fn sessions(
    host: &mut TideHost,
    s: &mut Service,
    tier: &str,
    info: &ModelInfo,
    count: usize,
) -> Result<(), (&'static str, i32)> {
    let mut requests = Vec::new();
    for (i, prompt) in PROMPTS.iter().cycle().take(count).enumerate() {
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
    let start = host.now_ms();
    while s.busy() {
        s.step(host, count).map_err(|_| ("wave", -5))?;
    }
    let ms = host.now_ms().saturating_sub(start);
    let after = status(s, host)?;
    let (waves, tokens) = (after.waves - before.waves, after.tokens - before.tokens);
    let per = (tokens * 100).checked_div(waves).unwrap_or(0);
    // Every session tokens over the wall time of the pass, prompts included.
    let together = (tokens * 100_000).checked_div(ms).unwrap_or(0);
    note(
        format!(
            "[TIDE-GATE] {tier}: {count} sessions, {waves} waves, {tokens} tokens, {}.{:02} tokens per wave, {ms} ms, {}.{:02} tokens/s together\n",
            per / 100,
            per % 100,
            together / 100,
            together % 100
        )
        .as_bytes(),
    );
    crate::gate_replay::replay(host, s, tier, info, &requests)
}
