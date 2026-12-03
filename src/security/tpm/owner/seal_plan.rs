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

//! What SEAL does from the TPM's state and the person's answer, decided
//! before any command is sent. Pure and alone in its file, with no type
//! from the rest of the TPM code, so verification extracts it and proves it
//! as built; seal.rs carries the plan out.

/// Why SEAL sends nothing; seal.rs answers each with its SealError.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlanRefusal {
    /// Condition 3: the lockout's authValue is set.
    AlreadySealed,
    /// Condition 4: the floor pair is missing or not the loader's.
    PairNotOurs,
    /// Condition 5: the person did not agree.
    NoConsent,
}

/// What SEAL does.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Plan {
    /// Nothing is sent.
    Refuse(PlanRefusal),
    /// Policy, probe, owner, lockout: a whole seal.
    Full,
    /// The probe through the owner policy, then the lockout alone.
    FinishLockout,
}

/// A set lockout refuses before anything else (condition 3); the pair and
/// consent gate both seals; and an owner already set is never sealed
/// again, since only `Full` changes the owner's authValue and `Full` needs
/// it clear.
pub const fn plan(owner_set: bool, lockout_set: bool, pair_ours: bool, consent: bool) -> Plan {
    if lockout_set {
        return Plan::Refuse(PlanRefusal::AlreadySealed);
    }
    if !pair_ours {
        return Plan::Refuse(PlanRefusal::PairNotOurs);
    }
    if !consent {
        return Plan::Refuse(PlanRefusal::NoConsent);
    }
    if owner_set {
        Plan::FinishLockout
    } else {
        Plan::Full
    }
}
