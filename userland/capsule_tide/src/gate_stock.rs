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
//! The stock timed run of the gate, the shape llama-bench measures: a
//! PROMPT-token prompt, then DECODE tokens after the first. The prompt is
//! the four Qwen prompts of the gate repeated to length: what the tokens say
//! does not change what a prompt of that length costs.

use crate::gate_timed::{timed_ask, Ask, Timed};
use crate::host::TideHost;
use alloc::vec::Vec;
use tide_abi::Priority;
use tide_engine::service::Service;

/// the default prompt length of llama-bench (pp512).
pub const PROMPT: usize = 512;
/// The tokens timed after the first (with it, llama-bench tg128).
pub const DECODE: u32 = 128;
/// The tokens the prompt repeats (the four prompts of the gate in a row).
const TEXT: [u32; 22] = [
    785, 6722, 315, 9625, 374, 7985, 264, 6386, 38242, 911, 279, 9396, 13, 17, 488, 220, 17, 284,
    750, 15801, 1445, 1648,
];

/// `timed_ask` on the stock prompt: PROMPT tokens, then DECODE after the
/// first, no stop token, no source.
pub fn timed(
    host: &mut TideHost,
    s: &mut Service,
    model: u32,
    priority: Priority,
    draft: (u32, u32),
) -> Result<Timed, (&'static str, i32)> {
    let prompt = prompt();
    let ask = Ask { prompt: &prompt, stop: &[], max_new: DECODE + 1, source: &[], seed: None };
    timed_ask(host, s, model, priority, draft, &ask)
}

/// The stock prompt: the four prompts of the gate repeated to PROMPT tokens.
pub fn prompt() -> Vec<u32> {
    TEXT.iter().copied().cycle().take(PROMPT).collect()
}
