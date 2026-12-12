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

//! The vote and salt a juror commits (nox/package/contracts/spec/
//! JURY-EVIDENCE.md). Bit i of a vote is claim i passing, for up to eight
//! claims; one claim the juror cannot judge means it commits nothing. The
//! salt comes from a secret the machine keeps, the panel, the machine and
//! the round, so a machine that restarts between its commit and its reveal
//! finds the same salt with nothing stored, and the redraw of a panel
//! commits under a salt of its own: a vote revealed in round 0 does not
//! show in the commitment of round 1. Pure; the hash is injected.

use nonos_marketplace_abi::Keccak;

use crate::abi::u64_word;

/// The most claims a vote has a bit for (settle_bounties.vy MAX_CLAIMS).
pub const MAX_CLAIMS: usize = 8;

/// The domain of the salt, hashed first.
pub const SALT_TAG: &[u8] = b"NONOS.nox.jury.salt.v1";

/// Bit i set when claim i passes; None when there is no claim, more than
/// MAX_CLAIMS, or one that cannot be judged.
pub fn claims_vote(passes: &[Option<bool>]) -> Option<u128> {
    if passes.is_empty() || passes.len() > MAX_CLAIMS {
        return None;
    }
    passes.iter().enumerate().try_fold(0u128, |v, (i, p)| Some(v | u128::from((*p)?) << i))
}

/// keccak256(keccak256(SALT_TAG), secret, juryId, machineId, round), each
/// a word.
pub fn vote_salt(
    k: &impl Keccak,
    secret: &[u8; 32],
    jury: &[u8; 32],
    machine: &[u8; 32],
    round: u8,
) -> [u8; 32] {
    let tag = k.keccak256(SALT_TAG);
    k.keccak256(&[tag, *secret, *jury, *machine, u64_word(u64::from(round))].concat())
}
