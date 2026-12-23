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
//! the share of time spent in that wait is bounded whoever asks. Beside it
//! each process holds a share of its own (`Shares`): OWN_BURST at once, then
//! one each OWN_REFILL_MS, so one process that keeps asking takes at most
//! half the machine's documents and leaves the rest to everyone else.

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

/// Documents one process may ask for back to back.
pub(crate) const OWN_BURST: u64 = 2;
/// The time that earns one process one more document: twice the machine's,
/// so a process alone takes at most half of them.
pub(crate) const OWN_REFILL_MS: u64 = 2 * REFILL_MS;

/// The turns of one process.
#[derive(Clone, Copy)]
struct Share {
    group: u32,
    tokens: u64,
    at_ms: u64,
}

impl Share {
    fn refresh(&mut self, now_ms: u64) {
        let earned = now_ms.saturating_sub(self.at_ms) / OWN_REFILL_MS;
        if earned > 0 {
            self.tokens = OWN_BURST.min(self.tokens.saturating_add(earned));
            self.at_ms += earned * OWN_REFILL_MS;
        }
    }
}

/// The shares of up to `N` processes. A process the table has not seen
/// takes the slot of one whose share is whole again, the same as a new
/// one; with none whole the ask is refused, never another's share taken.
pub(crate) struct Shares<const N: usize> {
    slots: [Option<Share>; N],
}

impl<const N: usize> Shares<N> {
    pub(crate) const fn new() -> Self {
        Shares { slots: [None; N] }
    }

    /// Whether `group` may have a document at `now_ms`, from its own share
    /// and then the machine's `pace`; takes a turn of both if so, and of
    /// neither if not.
    pub(crate) fn take(&mut self, group: u32, now_ms: u64, pace: &mut Pace) -> bool {
        for s in self.slots.iter_mut().flatten() {
            s.refresh(now_ms);
        }
        let at = match self.slots.iter().position(|s| s.is_some_and(|s| s.group == group)) {
            Some(at) => at,
            None => {
                let free = self.slots.iter().position(|s| s.is_none_or(|s| s.tokens == OWN_BURST));
                let Some(free) = free else { return false };
                self.slots[free] = Some(Share { group, tokens: OWN_BURST, at_ms: now_ms });
                free
            }
        };
        let Some(share) = &mut self.slots[at] else { return false };
        if share.tokens == 0 || !pace.take(now_ms) {
            return false;
        }
        share.tokens -= 1;
        true
    }
}
