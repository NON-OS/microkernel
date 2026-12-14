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
//! What a check reports: the step of each link passed, failed at a named field
//! with the reason, or was not reached because an earlier step failed; and
//! what each step could not check offline, said rather than hidden.

use alloc::vec::Vec;

use nonos_receipt::Link;

use crate::why::Why;

#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Status {
    Pass,
    Fail { field: &'static str, why: Why },
    NotReached,
}

/// What a passed step did not check, or what a reader must show beside it.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Note {
    /// Link 1 seals no tests: every reader shows it as "no tests".
    NoTests,
    TestFilesNotGiven,
    SourceNotGiven,
    ElfNotGiven,
    /// Inference records named by link 3 that the bundle does not carry.
    InferencesNotGiven(usize),
    /// The Lean sources were not given, so lean_tree_hash is unchecked.
    ProofSourcesNotGiven,
    /// The proofs were not re-run; only their digests were compared.
    ProofsNotRechecked,
    /// The axioms beyond the standard three, shown beside every seal.
    ExtraAxioms(u32),
    /// The admission kind, exactly as the event body carries it.
    AdmissionKind(u8),
    TrailerNotGiven,
    /// A program no longer running has no registry entry to compare.
    RegistryNotCompared,
    /// Link 7 is a publish document that checks: the values of PCR 8 and
    /// 9 it quotes. Every reader shows it as "quoted at publish, key not
    /// certified": no certificate says a TPM holds the key.
    QuotedAtPublish {
        pcr8: [u8; 32],
        pcr9: [u8; 32],
    },
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Step {
    pub link: Link,
    pub status: Status,
    pub notes: Vec<Note>,
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Report {
    /// One step per link, 1 to 7, in order.
    pub steps: Vec<Step>,
    /// L7, when the receipt framed far enough to hash.
    pub receipt_id: Option<[u8; 32]>,
}

impl Report {
    /// The first step that failed, if any.
    pub fn first_failure(&self) -> Option<&Step> {
        self.steps.iter().find(|s| matches!(s.status, Status::Fail { .. }))
    }

    /// Every step passed.
    pub fn passed(&self) -> bool {
        self.steps.iter().all(|s| s.status == Status::Pass)
    }
}
