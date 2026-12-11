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
//! One session on a model, alone and timed: its prompt, the time to its
//! first token, then the tokens after it, greedily (top_k 1) so a run is
//! the same work every time and the proposals of a draft are checked against
//! one answer (`gate_stock` gives the stock prompt). Times are the
//! the milliseconds of monotonic clock; the
//! the counters of the engine are read before and after. `gate_speed`, `gate_draft`
//! and `gate_fit` write what it measures.

use crate::gate_call::{body, call};
use crate::gate_steps::{status, steps};
use crate::host::TideHost;
use core::sync::atomic::{AtomicU64, Ordering};
use tide_abi::{Handle, KvBits, Mode, Op, OpenSession, Priority, PutSource, Receipt, Submit};
use tide_engine::service::{Host, Service};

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

/// What a timed session asks: its prompt and stop tokens, the tokens it
/// may make, a granted span it copies drafts from (empty for none), and
/// its seed. Without one each session takes a seed no other took, so the
/// engine memo never answers a run from an earlier one (receipts name
/// the seed); greedy runs make the same tokens whatever it is.
pub struct Ask<'a> {
    pub prompt: &'a [u32],
    pub stop: &'a [u32],
    pub max_new: u32,
    pub source: &'a [u32],
    pub seed: Option<u64>,
}

/// The seeds given out so far.
static SEEDS: AtomicU64 = AtomicU64::new(1);

/// The session on `model`, at `priority`, with `draft` proposing `draft_k`
/// tokens a wave (0 and 0 for none), asked `ask`. The session is closed
/// whatever the run did, so later counts of sessions alive do not carry it.
pub fn timed_ask(
    host: &mut TideHost,
    s: &mut Service,
    model: u32,
    priority: Priority,
    draft: (u32, u32),
    ask: &Ask,
) -> Result<Timed, (&'static str, i32)> {
    let spec = OpenSession {
        model,
        draft: draft.0,
        priority,
        mode: Mode::Deterministic,
        seed: ask.seed.unwrap_or_else(|| SEEDS.fetch_add(1, Ordering::Relaxed) << 32),
        kv_bits: KvBits::Q8,
        draft_k: draft.1,
        prefix: [0; 32],
    };
    let sess: Handle = call(s, host, Op::OpenSession, &spec, &[])
        .and_then(|b| body(&b))
        .map_err(|e| ("session", e))?;
    let granted = match ask.source.is_empty() {
        true => Ok(()),
        false => {
            let put = PutSource { session: sess.id, n_tokens: ask.source.len() as u32 };
            call(s, host, Op::PutSource, &put, &[ask.source, &[]])
                .map(|_| ())
                .map_err(|e| ("source", e))
        }
    };
    let submit = Submit {
        session: sess.id,
        max_new: ask.max_new,
        n_input: ask.prompt.len() as u32,
        n_stop: ask.stop.len() as u32,
        temperature_16: 0,
        top_k: 1,
        top_p_16: 65_536,
    };
    let run = granted.and_then(|()| status(host, s)).and_then(|before| {
        let begun = host.now_ms();
        let req: Handle = call(s, host, Op::Submit, &submit, &[ask.prompt, ask.stop])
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
