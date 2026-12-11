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
//! How often the machine produces an attestation document. Pure, and proven
//! on the host (kernel_proofs::attest_pace).
//!
//! Each document runs TPM commands in a busy wait, with interrupts masked
//! and the measurement and transport locks held, for as long as the TPM
//! takes. A network peer could start one per handshake on server images and
//! a capsule one per call (NKA-2026-092). Documents are now paced by one
//! bucket for the whole machine: BURST at once, then one each REFILL_MS, so
//! the share of time spent in that wait is bounded whoever asks.

/// Documents that may be made back to back.
pub(crate) const BURST: u64 = 4;
/// The time that earns one more document.
pub(crate) const REFILL_MS: u64 = 1_000;

pub(crate) struct Pace {
    tokens: u64,
    at_ms: u64,
}

impl Pace {
    pub(crate) const fn new() -> Self {
        Pace { tokens: BURST, at_ms: 0 }
    }

    /// Whether a document may be made at `now_ms`; takes its turn if so. A
    /// clock that reads earlier than the last refill earns nothing.
    pub(crate) fn take(&mut self, now_ms: u64) -> bool {
        let earned = now_ms.saturating_sub(self.at_ms) / REFILL_MS;
        if earned > 0 {
            self.tokens = BURST.min(self.tokens.saturating_add(earned));
            self.at_ms += earned * REFILL_MS;
        }
        if self.tokens == 0 {
            return false;
        }
        self.tokens -= 1;
        true
    }
}
