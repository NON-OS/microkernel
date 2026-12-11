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
//! Exact memoisation measured (T22): each member is asked the stock
//! request twice with the same seed. The first runs; the second has the
//! same receipt inputs and must be answered from the memo of the engine: no
//! wave, the same tokens. The `[TIDE-MEMO]` line gives both times, both
//! wave counts and whether the tokens are the same. Other timed runs take
//! seeds of their own (`gate_timed`), so none of them is answered so.

use crate::gate_stock::{prompt, DECODE};
use crate::gate_timed::{timed_ask, Ask};
use crate::host::TideHost;
use crate::stats::note;
use alloc::format;
use tide_abi::{ModelInfo, Priority};
use tide_engine::service::Service;

/// The seed both asks share; the timed runs' own seeds are multiples of 2^32.
const SEED: u64 = 7;

pub fn memo(
    host: &mut TideHost,
    s: &mut Service,
    label: &str,
    info: &ModelInfo,
) -> Result<(), (&'static str, i32)> {
    let prompt = prompt();
    let ask =
        Ask { prompt: &prompt, stop: &[], max_new: DECODE + 1, source: &[], seed: Some(SEED) };
    let first = timed_ask(host, s, info.handle, Priority::Interactive, (0, 0), &ask)?;
    let again = timed_ask(host, s, info.handle, Priority::Interactive, (0, 0), &ask)?;
    let same = if first.output == again.output { "the same" } else { "different" };
    let answered = if again.waves == 0 { "answered from the memo" } else { "computed again" };
    note(
        format!(
            "[TIDE-MEMO] {label}: {} tokens in {} ms over {} waves; again in {} ms over {} waves, {answered}; {same} tokens\n",
            first.tokens,
            first.first_ms + first.decode_ms,
            first.waves,
            again.first_ms + again.decode_ms,
            again.waves,
        )
        .as_bytes(),
    );
    Ok(())
}
