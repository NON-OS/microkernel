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
//! The prompt cache of the Tide backend. Each prompt is kept, once
//! answered, as the one prefix of the engine; the next prompt opens its
//! session on the head the two share, so the system text, the task and
//! the code an attempt is shown again are read from the cache, not run
//! again. Only the tokens after the shared head are run.

use tide_abi::KvBits;
use tide_bench::best;
use tide_engine::engine::{Engine as Core, ModelId};

use super::tide_open::Open;

/// The width the backend keeps every cache at.
pub const BITS: KvBits = KvBits::Q8;

/// Fewest shared tokens worth reading from the kept prompt.
const LEAST: usize = 16;

/// An engine for `o` with no prompt kept.
pub fn fresh(o: &Open) -> Core {
    let id = ModelId { sha256: o.sha256, cpu_class: best().class, engine_version: 1 };
    Core::new(o.model.cfg, id)
}

/// The prefix to open the session of `input` on, and how many tokens of
/// `input` it holds: the head the kept prompt shares with `input`, short
/// of its last token so at least one token is run. All zero for none.
pub fn on(core: &mut Core, input: &[u32]) -> Result<([u8; 32], usize), i32> {
    let Some(id) = core.prefix_ids().pop() else {
        return Ok(([0; 32], 0));
    };
    let kept = core.prefix_tokens(&id).unwrap_or_default();
    let most = input.len().saturating_sub(1);
    let same = kept.iter().zip(input).take_while(|(a, b)| a == b).count().min(most);
    match same {
        n if n < LEAST => Ok(([0; 32], 0)),
        n if n == kept.len() => Ok((id, n)),
        n => Ok((core.head_prefix(&id, BITS, n)?, n)),
    }
}

/// Closes `session` and keeps its first `prompt` tokens as the one prefix,
/// forgetting every other.
pub fn keep(core: &mut Core, session: u64, prompt: usize) -> Result<(), i32> {
    let kept = core.keep_prefix(session, prompt)?;
    for id in core.prefix_ids().into_iter().filter(|id| *id != kept) {
        core.forget_prefix(&id)?;
    }
    Ok(())
}
