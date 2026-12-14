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
//! One session on a model, alone and timed (`gate_timed`), in the shape
//! llama.cpp llama-bench measures: the `[TIDE-SPEED]` line the ladder
//! sets beside llama-bench pp512 and tg128 on the same machine and
//! model. The session is interactive, so the whole prompt goes into one
//! step as llama.cpp sends it as one batch. The rate of the prompt counts the
//! time to the first token, which holds the prompt and one decode step.

use crate::gate_stock::{timed, PROMPT};
use crate::gate_timed::Timed;
use crate::host::TideHost;
use crate::stats::note;
use alloc::format;
use alloc::string::String;
use tide_abi::{ModelInfo, Priority};
use tide_engine::service::Service;

/// Runs the timed session on `info`, writes its `[TIDE-SPEED]` line, and
/// gives what it measured.
pub fn speed(
    host: &mut TideHost,
    s: &mut Service,
    label: &str,
    info: &ModelInfo,
) -> Result<Timed, (&'static str, i32)> {
    let before = crate::workers::counts();
    let t = timed(host, s, info.handle, Priority::Interactive, (0, 0))?;
    let pool = crate::workers::counts().since(before);
    note(
        format!(
            "[TIDE-SPEED] {label}: prompt {PROMPT} tokens, first token {} ms, {} tokens/s prompt; {} tokens in {} ms, {} tokens/s decode\n",
            t.first_ms,
            rate(PROMPT as u64, t.first_ms),
            t.decoded,
            t.decode_ms,
            rate(t.decoded, t.decode_ms),
        )
        .as_bytes(),
    );
    // What the crew did over the session: whether the workers took a
    // share of its chunks, or the poster waited for them and woke them,
    // and how many of them the rounds now take.
    let (width, hands) = crate::workers::width();
    note(format!("[TIDE-POOL] {label}: {pool}; width {width} of {hands}\n").as_bytes());
    Ok(t)
}

/// `n` tokens over `ms` as tokens a second with two decimals; "-" when the
/// clock saw no time pass.
pub fn rate(n: u64, ms: u64) -> String {
    match (n * 100_000).checked_div(ms) {
        Some(r) => format!("{}.{:02}", r / 100, r % 100),
        None => String::from("-"),
    }
}
