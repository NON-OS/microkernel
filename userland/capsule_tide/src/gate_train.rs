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
//! The night of the drafter measured (T11), on a class with a draft: each coder
//! continues ASKS snippets of the Rust of this tree, ANSWER tokens each, with the
//! draft proposing, so its engine keeps the answers as lessons; then the
//! night runs (`night::tonight`) and `[TIDE-TRAIN]` gives the lessons, the
//! examples, held-out acceptance before and after, whether the drafter
//! kept a new adapter (its digest), the milliseconds and the memory it
//! took. The speculative run (`gate_draft`) then runs again, under the
//! tier `<tier>/night`, to show what the adapter changes in the waves.

use crate::gate_draft::DRAFT_K;
use crate::gate_timed::{timed_ask, Ask};
use crate::host::TideHost;
use crate::stats::note;
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;
use tide_abi::{ModelInfo, Priority};
use tide_engine::service::Service;

/// The Rust the coders continue: files of the engine, as they are.
const SOURCES: [&str; 3] = [
    include_str!("../../tide_engine/src/engine/memo.rs"),
    include_str!("../../tide_engine/src/engine/copy.rs"),
    include_str!("../../tide_engine/src/adapt/night.rs"),
];
const ASKS: usize = 12;
const LINES: usize = 10;
const ANSWER: u32 = 48;

/// The ASKS snippets: LINES lines of a source, in turn from each source.
fn snippets() -> Vec<String> {
    let mut out = Vec::new();
    let mut at = [16usize; 3];
    while out.len() < ASKS {
        let k = out.len() % SOURCES.len();
        let lines: Vec<&str> = SOURCES[k].lines().skip(at[k]).take(LINES).collect();
        at[k] += LINES;
        out.push(lines.join("\n") + "\n");
    }
    out
}

pub fn train(
    host: &mut TideHost,
    s: &mut Service,
    label: &str,
    info: &ModelInfo,
    draft: &ModelInfo,
) -> Result<(), (&'static str, i32)> {
    let words = host.words(info.handle).ok_or(("vocabulary", tide_abi::errno::EINVAL))?;
    let asks: Vec<(Vec<u32>, Vec<u32>)> = snippets()
        .iter()
        .map(|code| {
            let user = format!("Continue this Rust code.\n\n```rust\n{code}");
            agent_tokens::chat(words, &[("user", &user)])
        })
        .collect();
    for (prompt, stop) in &asks {
        let ask = Ask { prompt, stop, max_new: ANSWER, source: &[], seed: None };
        timed_ask(host, s, info.handle, Priority::Wave, (draft.handle, DRAFT_K), &ask)?;
    }
    let runs = crate::night::tonight(host, s);
    let Some((_, n, ms)) = runs.into_iter().find(|(m, _, _)| *m == info.handle) else {
        note(format!("[TIDE-TRAIN] {label}: no lessons\n").as_bytes());
        return Ok(());
    };
    let kept = crate::night::kept(&n);
    note(
        format!(
            "[TIDE-TRAIN] {label}: {} lessons, {} examples learned, held-out {} -> {} of {}; {kept}; {ms} ms, {} MiB\n",
            n.lessons, n.learned, n.before, n.after, n.held, n.bytes >> 20
        )
        .as_bytes(),
    );
    Ok(())
}
