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

//! Consent to one thing leaving the machine, pure. A capsule asks with the
//! digest of what it wants to send; the kernel arms a code it shows only on
//! the console (console.rs). Whoever types that code back approves that one
//! digest, once, and the send path takes the approval for that digest and
//! no other (docs/hardware/hwreport.md, item 1; abi/receipt_chain.md §5).
//! kernel_proofs::send_consent holds every sequence of these.
//!
//! One ask and one approval at a time, as dev_roots/pending.rs holds one
//! root: a queue invites a flood and a confirmation of the wrong one.

pub type Digest = [u8; 32];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Consent {
    asked: Option<(Digest, u32)>,
    approved: Option<Digest>,
}

impl Consent {
    pub(super) const fn new() -> Self {
        Self { asked: None, approved: None }
    }

    /// A new ask, which drops any ask still open and any approval not yet
    /// taken: what was approved is no longer what is being asked about.
    pub(super) fn arm(&mut self, digest: Digest, code: u32) {
        self.asked = Some((digest, code));
        self.approved = None;
    }

    /// True while an ask waits for its one guess.
    pub(super) fn is_open(&self) -> bool {
        self.asked.is_some()
    }

    /// One try at the open ask: true, and the digest approved, when both the
    /// digest and the code match. The ask is closed either way, so a caller
    /// gets one guess a code.
    pub(super) fn redeem(&mut self, digest: Digest, answer: u32) -> bool {
        let Some((asked, code)) = self.asked.take() else {
            return false;
        };
        let ok = asked == digest && code == answer;
        if ok {
            self.approved = Some(digest);
        }
        ok
    }

    /// The check of the send path: true once, for the digest approved. Another
    /// digest is refused and leaves the approval for the one it was for.
    pub(super) fn take(&mut self, digest: Digest) -> bool {
        if self.approved != Some(digest) {
            return false;
        }
        self.approved = None;
        true
    }
}

impl Default for Consent {
    fn default() -> Self {
        Self::new()
    }
}
