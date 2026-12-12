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

//! When a draw or an audit is sent, and with what seed proof, as
//! nox/vyper/src/block_mix.vy, jury_draw.vy and tpm_audit.vy decide it. A
//! call sent when the chain is at `head` lands in block head + 1 at the
//! earliest; the plan is made for that block and keeps MARGIN blocks clear
//! of the end of the proof window, so a call does not land past it with a
//! header it would then refuse. Pure: the head comes from the caller.

/// block_mix.PROOF_BLOCKS: a proof up to this many blocks after the seed
/// block, the hash after.
pub const PROOF_BLOCKS: u64 = 128;
/// The EVM keeps the hash of the last 256 blocks.
pub const HASH_BLOCKS: u64 = 256;
/// jury_state.EPOCH_BLOCKS and tpm_audit.AUDIT_EPOCH.
pub const EPOCH_BLOCKS: u64 = 7_200;
/// Blocks kept clear of the end of the proof window.
pub const MARGIN: u64 = 16;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Seed {
    /// Nothing to send before the chain reaches this head.
    Wait(u64),
    /// Send with the header of this block.
    Header(u64),
    /// Send with no header: the hash seeds the draw, or the draw block
    /// moves forward.
    Bare,
}

/// How to draw a panel whose draw block is `draw_block`.
pub fn draw_seed(draw_block: u64, head: u64) -> Seed {
    let at = head.saturating_add(1);
    let passed = at.saturating_sub(draw_block);
    if at <= draw_block {
        Seed::Wait(draw_block)
    } else if at / EPOCH_BLOCKS != draw_block / EPOCH_BLOCKS || passed > HASH_BLOCKS {
        Seed::Bare
    } else {
        window(draw_block, passed)
    }
}

/// How to open the audit of the epoch of `head + 1`, or None once its
/// window of HASH_BLOCKS after the first block of the epoch has passed.
pub fn audit_seed(head: u64) -> Option<Seed> {
    let at = head.saturating_add(1);
    let seed_block = at / EPOCH_BLOCKS * EPOCH_BLOCKS;
    match at.saturating_sub(seed_block) {
        0 => Some(Seed::Wait(seed_block)),
        passed if passed > HASH_BLOCKS.saturating_sub(MARGIN) => None,
        passed => Some(window(seed_block, passed)),
    }
}

fn window(seed_block: u64, passed: u64) -> Seed {
    if passed <= PROOF_BLOCKS.saturating_sub(MARGIN) {
        Seed::Header(seed_block)
    } else if passed <= PROOF_BLOCKS {
        Seed::Wait(seed_block.saturating_add(PROOF_BLOCKS))
    } else {
        Seed::Bare
    }
}
