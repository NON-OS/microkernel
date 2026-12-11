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
//! The session a timed run opens: deterministic, 8-bit caches, and a seed
//! of its own unless the ask names one.

use core::sync::atomic::{AtomicU64, Ordering};
use tide_abi::{KvBits, Mode, OpenSession, Priority};

/// The seeds given out so far.
static SEEDS: AtomicU64 = AtomicU64::new(1);

/// The session on `model` at `priority`, with `draft` proposing `draft.1`
/// tokens a wave (0 and 0 for none), seeded by `seed` or by a seed no
/// other session took.
pub fn spec(model: u32, priority: Priority, draft: (u32, u32), seed: Option<u64>) -> OpenSession {
    OpenSession {
        model,
        draft: draft.0,
        priority,
        mode: Mode::Deterministic,
        seed: seed.unwrap_or_else(|| SEEDS.fetch_add(1, Ordering::Relaxed) << 32),
        kv_bits: KvBits::Q8,
        draft_k: draft.1,
        prefix: [0; 32],
    }
}
