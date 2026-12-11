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
//! Copy drafts measured (T20): each coder of the class is asked to rename
//! a function throughout a real file of this tree (the memo of the engine,
//! embedded at build) and to reply with the whole file, the work an agent
//! editing code does. The first ANSWER tokens are timed alone, then again
//! with the file granted to the session (`put_source`), greedily, so both
//! make the same tokens. The `[TIDE-COPY]` line gives both decode rates,
//! the speedup, the share of the answer copied from the file and kept, the
//! tokens a wave made, and whether the two answers are the same.

use crate::gate_speed::rate;
use crate::gate_timed::{timed_ask, Ask};
use crate::host::TideHost;
use crate::stats::note;
use alloc::format;
use tide_abi::{ModelInfo, Priority};
use tide_engine::service::Service;

/// The file the coder edits, as it is in the tree.
const FILE: &str = include_str!("../../tide_engine/src/engine/memo.rs");
const ASK: &str = "Rename the function `key` to `memo_key` everywhere in this file. \
Reply with the whole file and nothing else.";
/// The tokens of the answer timed.
const ANSWER: u32 = 256;

pub fn copy(
    host: &mut TideHost,
    s: &mut Service,
    label: &str,
    info: &ModelInfo,
) -> Result<(), (&'static str, i32)> {
    let words = host.words(info.handle).ok_or(("vocabulary", tide_abi::errno::EINVAL))?;
    let user = format!("{ASK}\n\n```rust\n{FILE}```");
    let (prompt, stop) = agent_tokens::chat(words, &[("user", &user)]);
    let source = words.plain(FILE);
    let plain = Ask { prompt: &prompt, stop: &stop, max_new: ANSWER, source: &[], seed: None };
    let alone = timed_ask(host, s, info.handle, Priority::Interactive, (0, 0), &plain)?;
    let granted = Ask { source: &source, ..plain };
    let with = timed_ask(host, s, info.handle, Priority::Interactive, (0, 0), &granted)?;
    let speedup = (alone.decode_ms * 100).checked_div(with.decode_ms).unwrap_or(0);
    let kept = (with.accepted * 100).checked_div(with.tokens).unwrap_or(0);
    let per_wave = (with.tokens * 100).checked_div(with.waves).unwrap_or(0);
    let same = if alone.output == with.output { "the same" } else { "different" };
    note(
        format!(
            "[TIDE-COPY] {label}: {} tokens of a {} token file; without {} ms, {} tokens/s; with {} ms, {} tokens/s; speedup {}.{:02}; copied {} of {} tokens ({kept}%), {}.{:02} tokens a wave; {same} tokens\n",
            with.tokens,
            source.len(),
            alone.decode_ms,
            rate(alone.decoded, alone.decode_ms),
            with.decode_ms,
            rate(with.decoded, with.decode_ms),
            speedup / 100,
            speedup % 100,
            with.accepted,
            with.tokens,
            per_wave / 100,
            per_wave % 100,
        )
        .as_bytes(),
    );
    Ok(())
}
