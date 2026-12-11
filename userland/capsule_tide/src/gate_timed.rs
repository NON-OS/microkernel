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
//! One session on a model, alone and timed: a PROMPT-token prompt, the time
//! to its first token, then DECODE more, greedily (top_k 1) so a run is
//! the same work every time and the proposals of a draft are checked against
//! one answer. The prompt is the four Qwen prompts of the gate repeated to
//! length: what the tokens say does not change what a prompt of that
//! length costs. Times are the milliseconds of the monotonic clock; the
//! the counters of the engine are read before and after. `gate_speed`, `gate_draft`
//! and `gate_fit` write what it measures.

use crate::gate_call::{body, call, Nothing};
use crate::host::TideHost;
use alloc::vec::Vec;
use tide_abi::{Handle, KvBits, Mode, Op, OpenSession, Priority, Receipt, Status, Submit};
use tide_engine::service::{Host, Service};

/// the default prompt length of llama-bench (pp512).
pub const PROMPT: usize = 512;
/// The tokens timed after the first (with it, llama-bench tg128).
pub const DECODE: u32 = 128;
/// The tokens the prompt repeats (the four prompts of the gate in a row).
const TEXT: [u32; 22] = [
    785, 6722, 315, 9625, 374, 7985, 264, 6386, 38242, 911, 279, 9396, 13, 17, 488, 220, 17,
    284, 750, 15801, 1445, 1648,
];

/// What one timed session measured: milliseconds to the first token; the
/// tokens after it and their milliseconds; the waves of the engine, tokens,
/// drafted tokens kept and bytes streamed; the digest of the output.
pub struct Timed {
    pub first_ms: u64,
    pub decoded: u64,
    pub decode_ms: u64,
    pub waves: u64,
    pub tokens: u64,
    pub accepted: u64,
    pub streamed: u64,
    pub output: [u8; 32],
}

/// The session on `model`, at `priority`, with `draft` proposing `draft_k`
/// tokens a wave (0 and 0 for none). The session is closed whatever the
/// run did, so later counts of sessions alive do not carry it.
pub fn timed(
    host: &mut TideHost,
    s: &mut Service,
    model: u32,
    priority: Priority,
    draft: (u32, u32),
) -> Result<Timed, (&'static str, i32)> {
    let spec = OpenSession {
        model,
        draft: draft.0,
        priority,
        mode: Mode::Deterministic,
        seed: 1,
        kv_bits: KvBits::Q8,
        draft_k: draft.1,
        prefix: [0; 32],
    };
    let sess: Handle = call(s, host, Op::OpenSession, &spec, &[])
        .and_then(|b| body(&b))
        .map_err(|e| ("session", e))?;
    let prompt: Vec<u32> = TEXT.iter().copied().cycle().take(PROMPT).collect();
    let ask = Submit {
        session: sess.id,
        max_new: DECODE + 1,
        n_input: PROMPT as u32,
        n_stop: 0,
        temperature_16: 0,
        top_k: 1,
        top_p_16: 65_536,
    };
    let run = status(host, s).and_then(|before| {
        let begun = host.now_ms();
        let req: Handle = call(s, host, Op::Submit, &ask, &[&prompt, &[]])
            .and_then(|b| body(&b))
            .map_err(|e| ("submit", e))?;
        let (first, made, ended) = steps(host, s)?;
        let after = status(host, s)?;
        let receipt: Receipt = call(s, host, Op::Receipt, &req, &[])
            .and_then(|b| body(&b))
            .map_err(|e| ("receipt", e))?;
        Ok(Timed {
            first_ms: first.saturating_sub(begun),
            decoded: made.saturating_sub(1) as u64,
            decode_ms: ended.saturating_sub(first),
            waves: after.waves - before.waves,
            tokens: after.tokens - before.tokens,
            accepted: after.drafted_accepted - before.drafted_accepted,
            streamed: after.bytes_streamed - before.bytes_streamed,
            output: receipt.output_sha256,
        })
    });
    let closed = call(s, host, Op::CloseSession, &sess, &[]).map_err(|e| ("close", e));
    let t = run?;
    closed?;
    Ok(t)
}

fn status(host: &mut TideHost, s: &mut Service) -> Result<Status, (&'static str, i32)> {
    call(s, host, Op::Status, &Nothing, &[]).and_then(|b| body(&b)).map_err(|e| ("status", e))
}

/// Steps until the session is done: the clock at its first token, the
/// tokens it made, the clock at its last.
fn steps(host: &mut TideHost, s: &mut Service) -> Result<(u64, usize, u64), (&'static str, i32)> {
    let (mut first, mut made) = (None, 0);
    while s.busy() {
        made += s.step(host, 1).map_err(|_| ("wave", -5))?;
        if made > 0 && first.is_none() {
            first = Some(host.now_ms());
        }
    }
    let ended = host.now_ms();
    Ok((first.unwrap_or(ended), made, ended))
}
