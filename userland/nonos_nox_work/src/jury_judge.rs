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

//! The vote of a juror on a sealed-tests proof bounty (PROOF-BOUNTY.md,
//! Sealed tests; JURY-EVIDENCE.md, kind 5): open the wrap (nonos_nox_chunks
//! open_vault_key), then the vault, then run the tests on the solution of
//! each revealed claim in claim order; a proofHash is the SHA-256 of the
//! solution. What the poster owes and does not give (a seal, a wrap that
//! opens, a vault matching its commitment, tests) is bit 7 alone once the
//! wait is over; what a claimant owes and does not give (a reveal, a
//! solution hashing to it) is its bit clear; what the juror cannot do (no
//! seal key, a run that cannot finish) is no vote. Pure; tests a Runner.

use alloc::vec::Vec;
use nonos_hash::sha256;
use nonos_marketplace_abi::Keccak;

use crate::{jury_vote::claims_vote, vault::open_vault};

/// NoxProofBounty.SEAL_FAILED_BIT (the seal did not open), so a sealed
/// bounty has at most 7 claims.
pub const SEAL_FAILED: u128 = 1 << 7;
pub const MAX_SEALED_CLAIMS: usize = 7;

/// The seal of the panel: no Sealed log yet, an empty wrap (no key of its
/// own), a wrap that did not open, or the vault key it opened to.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Seal {
    NotYet,
    NoKey,
    Failed,
    Key([u8; 32]),
}

/// One claim, in claim order: its proofHash if revealed, and the solution
/// the claimant serves, if the juror has it.
#[derive(Clone, Copy)]
pub struct Claim<'a> {
    pub proof_hash: Option<[u8; 32]>,
    pub solution: Option<&'a [u8]>,
}

/// Whether `archive` holds tests, each one a runner takes; and the run on
/// `solution`: Some(pass), or None when it cannot finish on this machine.
pub trait Runner {
    fn tests_ok(&self, archive: &[u8]) -> bool;
    fn run(&self, archive: &[u8], solution: &[u8]) -> Option<bool>;
}

/// The vote to commit; a wait, as something owed is not here and the wait
/// is not over; or no vote, as this juror cannot judge.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Judged {
    Vote(u128),
    Wait,
    Abstain,
}

/// The bounty: id, vaultCommit, and the vaultHash and ciphertext served.
pub struct Bounty<'a> {
    pub id: [u8; 32],
    pub vault_commit: [u8; 32],
    pub vault: Option<([u8; 32], &'a [u8])>,
}

/// The vote of this juror; `late` once the commit window closes within the
/// margin the juror needs, so the wait for what is owed is over.
pub fn judge(
    k: &impl Keccak,
    bounty: &Bounty<'_>,
    seal: Seal,
    claims: &[Claim<'_>],
    runner: &impl Runner,
    late: bool,
) -> Judged {
    if claims.len() > MAX_SEALED_CLAIMS {
        return Judged::Abstain;
    }
    let key = match seal {
        Seal::NoKey => return Judged::Abstain,
        Seal::Failed => return Judged::Vote(SEAL_FAILED),
        Seal::NotYet => return owed(late),
        Seal::Key(key) => key,
    };
    let Some((hash, ciphertext)) = bounty.vault else { return owed(late) };
    let opened = open_vault(k, (&bounty.id, &bounty.vault_commit), (&hash, &key), ciphertext);
    let Some(archive) = opened.ok().filter(|a| runner.tests_ok(a)) else {
        return Judged::Vote(SEAL_FAILED);
    };
    if !late && claims.iter().any(|c| c.proof_hash.is_some() && c.solution.is_none()) {
        return Judged::Wait;
    }
    let passes: Vec<Option<bool>> = claims.iter().map(|c| pass(&archive, c, runner)).collect();
    claims_vote(&passes).map_or(Judged::Abstain, Judged::Vote)
}

fn owed(late: bool) -> Judged {
    if late {
        Judged::Vote(SEAL_FAILED)
    } else {
        Judged::Wait
    }
}

/// A claim passes when revealed, served, hashing to its proofHash and
/// passing the tests; None when the run cannot finish here.
fn pass(archive: &[u8], claim: &Claim<'_>, runner: &impl Runner) -> Option<bool> {
    match (claim.proof_hash, claim.solution) {
        (Some(h), Some(s)) if sha256(s) == h => runner.run(archive, s),
        _ => Some(false),
    }
}
