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
//! the console (console.rs). The process that asked types that code back to
//! approve that one digest, once, and the send path takes the approval for
//! that digest sent by that process and no other (docs/hardware/hwreport.md,
//! item 1; abi/receipt_chain.md §5).
//! kernel_proofs::send_consent holds every sequence of these.
//!
//! One ask and one approval at a time, as dev_roots/pending.rs holds one
//! root: a queue invites a flood and a confirmation of the wrong one.

pub type Digest = [u8; 32];

/// The process an ask and its approval belong to.
pub type Pid = u32;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Consent {
    asked: Option<(Digest, u32, Pid)>,
    approved: Option<(Digest, Pid)>,
}

impl Consent {
    pub(super) const fn new() -> Self {
        Self { asked: None, approved: None }
    }

    /// A new ask by `pid`, which drops any ask still open and any approval
    /// not yet taken: what was approved is no longer what is being asked about.
    pub(super) fn arm(&mut self, digest: Digest, code: u32, pid: Pid) {
        self.asked = Some((digest, code, pid));
        self.approved = None;
    }

    /// True while an ask of `pid` waits for its one guess.
    pub(super) fn is_open_for(&self, pid: Pid) -> bool {
        self.asked.is_some_and(|(_, _, by)| by == pid)
    }

    /// One try by `pid` at the open ask: true, and the digest approved for
    /// `pid`, when it asked and both the digest and the code match. A try by
    /// another process is refused and leaves the ask open; a try by the asker
    /// closes it either way, so it gets one guess a code.
    pub(super) fn redeem(&mut self, digest: Digest, answer: u32, pid: Pid) -> bool {
        if !self.is_open_for(pid) {
            return false;
        }
        let Some((asked, code, _)) = self.asked.take() else {
            return false;
        };
        let ok = asked == digest && code == answer;
        if ok {
            self.approved = Some((digest, pid));
        }
        ok
    }

    /// The check of the send path: true once, for the digest approved, sent
    /// by the process it was approved for. Anything else is refused and
    /// leaves the approval as it was.
    pub(super) fn take(&mut self, digest: Digest, sender: Pid) -> bool {
        if self.approved != Some((digest, sender)) {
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
