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
//! Speculative waves measured (B4): each member of the class decodes the
//! same prompt alone twice as a wave session, without a draft and then
//! with the draft of the class proposing DRAFT_K tokens a wave, and the
//! `[TIDE-DRAFT]` line gives both rates, the speedup, the share of the
//! output the draft proposed and the wave kept, and the tokens a wave made.
//! Both runs are greedy, so the draft is checked against one answer and
//! both make the same tokens. A member whose vocabulary the draft does not
//! share is refused by the engine, and the line says so.

use crate::gate_speed::rate;
use crate::gate_stock::timed;
use crate::host::TideHost;
use crate::stats::note;
use alloc::format;
use tide_abi::{ModelInfo, Priority};
use tide_engine::service::Service;

/// Tokens the draft proposes a wave: four is where a 0.5B draft
/// proposals still mostly hold against a 7B to 32B coder.
pub const DRAFT_K: u32 = 4;

/// Runs both sessions on `info`, the second with `draft`, and writes the
/// `[TIDE-DRAFT]` line.
pub fn draft(
    host: &mut TideHost,
    s: &mut Service,
    label: &str,
    info: &ModelInfo,
    draft: (&str, &ModelInfo),
) -> Result<(), (&'static str, i32)> {
    let alone = timed(host, s, info.handle, Priority::Wave, (0, 0))?;
    let with = timed(host, s, info.handle, Priority::Wave, (draft.1.handle, DRAFT_K))?;
    // Hundredths: the speedup is the decode time saved, the same tokens made.
    let speedup = (alone.decode_ms * 100).checked_div(with.decode_ms).unwrap_or(0);
    let kept = (with.accepted * 100).checked_div(with.tokens).unwrap_or(0);
    let per_wave = (with.tokens * 100).checked_div(with.waves).unwrap_or(0);
    note(
        format!(
            "[TIDE-DRAFT] {label} with {}: k {DRAFT_K}, {} tokens in {} ms, {} tokens/s; without {} ms, {} tokens/s; speedup {}.{:02}; drafted {} of {} tokens ({kept}%), {}.{:02} tokens a wave\n",
            draft.0,
            with.decoded,
            with.decode_ms,
            rate(with.decoded, with.decode_ms),
            alone.decode_ms,
            rate(alone.decoded, alone.decode_ms),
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
