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

//! One session on a model, alone and timed, in the shape llama.cpp
//! llama-bench measures: a PROMPT-token prompt, the time to its first
//! token, then DECODE more tokens one at a time. The line it writes,
//! `[TIDE-SPEED]`, is what the ladder sets beside the pp512 of llama-bench and
//! tg128 on the same machine and model.
//!
//! The prompt is the four Qwen prompts of the gate repeated to length: what the
//! tokens say does not change the work a prompt of that length costs. The
//! session is interactive, so the whole prompt goes into one step as
//! llama.cpp sends it as one batch, and sampling is greedy (top_k 1), so the
//! sampler costs what the does of llama-bench. The rate of the prompt counts the
//! time to the first token, which holds the prompt and one decode step.
//! Times are the milliseconds of the monotonic clock.

use crate::gate_call::{body, call};
use crate::host::TideHost;
use crate::stats::note;
use alloc::format;
use alloc::vec::Vec;
use tide_abi::{Handle, KvBits, Mode, ModelInfo, Op, OpenSession, Priority, Submit};
use tide_engine::service::{Host, Service};

/// the default prompt length of llama-bench (pp512).
const PROMPT: usize = 512;
/// The tokens timed after the first (with it, llama-bench tg128).
const DECODE: u32 = 128;
/// The tokens the prompt repeats (the four prompts of the gate in a row).
const TEXT: [u32; 22] = [
    785, 6722, 315, 9625, 374, 7985, 264, 6386, 38242, 911, 279, 9396, 13, 17, 488, 220, 17,
    284, 750, 15801, 1445, 1648,
];

/// Runs the timed session on `info` and writes its `[TIDE-SPEED]` line.
pub fn speed(
    host: &mut TideHost,
    s: &mut Service,
    label: &str,
    info: &ModelInfo,
) -> Result<(), (&'static str, i32)> {
    let spec = OpenSession {
        model: info.handle,
        draft: 0,
        priority: Priority::Interactive,
        mode: Mode::Deterministic,
        seed: 1,
        kv_bits: KvBits::Q8,
        draft_k: 0,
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
    let begun = host.now_ms();
    let timed = call(s, host, Op::Submit, &ask, &[&prompt, &[]])
        .map_err(|e| ("submit", e))
        .and_then(|_| run(host, s));
    // The session goes whatever the run did, so the gate later counts
    // of sessions alive do not carry it.
    let closed = call(s, host, Op::CloseSession, &sess, &[]).map_err(|e| ("close", e));
    let (first, made, ended) = timed?;
    closed?;
    let ttft = first.saturating_sub(begun);
    let decode = ended.saturating_sub(first);
    let after = made.saturating_sub(1) as u64;
    note(
        format!(
            "[TIDE-SPEED] {label}: prompt {PROMPT} tokens, first token {ttft} ms, {} tokens/s prompt; {after} tokens in {decode} ms, {} tokens/s decode\n",
            rate(PROMPT as u64, ttft),
            rate(after, decode),
        )
        .as_bytes(),
    );
    Ok(())
}

/// Steps until the session is done: the clock at its first token, the
/// tokens it made, the clock at its last.
fn run(host: &mut TideHost, s: &mut Service) -> Result<(u64, usize, u64), (&'static str, i32)> {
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

/// `n` tokens over `ms` as tokens a second with two decimals; "-" when the
/// clock saw no time pass.
fn rate(n: u64, ms: u64) -> alloc::string::String {
    match (n * 100_000).checked_div(ms) {
        Some(r) if ms > 0 => format!("{}.{:02}", r / 100, r % 100),
        _ => alloc::string::String::from("-"),
    }
}
