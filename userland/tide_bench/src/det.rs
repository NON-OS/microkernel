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
//! the run of tide-det: SESSIONS deterministic sessions on the prompts of
//! `prompts::prefill`, each sampling at temperature 0.7, top-k 40 and top-p
//! 0.9 with its own seed, run to their end; each request receipt and its
//! the bytes of inference record.

use crate::prompts;
use tide_abi::{KvBits, Mode, Priority, Receipt};
use tide_engine::engine::{Engine, Runner, SessionSpec, Submission};

/// Each request receipt, and its inference record as the bytes of a file.
pub fn run(
    e: &mut Engine,
    runner: &mut dyn Runner,
    n: usize,
    want: u32,
) -> Result<Vec<(Receipt, Vec<u8>)>, String> {
    let (_, tokens, last) = prompts::prefill(n);
    let mut start = 0;
    let mut asked = Vec::new();
    for (i, end) in last.into_iter().enumerate() {
        let spec = SessionSpec {
            priority: Priority::Wave,
            mode: Mode::Deterministic,
            seed: i as u64 + 1,
            kv_bits: KvBits::F16,
            prefix: [0; 32],
            draft_k: 0,
        };
        let s = e.open_session(spec).map_err(|e| format!("session {e}"))?;
        let ask = Submission {
            input: &tokens[start..=end],
            stop: &[],
            max_new: want,
            temperature_16: 45_875,
            top_k: 40,
            top_p_16: 58_982,
        };
        asked.push(e.submit(s, ask).map_err(|e| format!("submit {e}"))?);
        start = end + 1;
    }
    while e.step(runner, None, n).map_err(|e| format!("{e:?}"))? > 0 {}
    let record = |r: u64| {
        let (head, context, output) = e.record(r).map_err(|e| format!("record {e}"))?;
        Ok((head.receipt, crate::records::encode(&head, &context, &output)?))
    };
    asked.iter().map(|r| record(*r)).collect()
}
