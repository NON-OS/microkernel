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

//! The record of one log the feed reads.

/// One log the feed reads, decoded. Ids are those of the contracts; amounts are
/// in wei of NOX; times are Unix seconds; `block` is where the log landed.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Record {
    Listed {
        listing_id: [u8; 32],
        machine_id: [u8; 32],
        kind: u8,
        price_model: u8,
        price: u128,
        payout: [u8; 20],
    },
    Delisted {
        listing_id: [u8; 32],
    },
    OrderClosed {
        order_id: [u8; 32],
        outcome: u8,
    },
    BountyPosted {
        bounty_id: [u8; 32],
        poster: [u8; 20],
        reward: u128,
        claim_end: u64,
        reveal_end: u64,
    },
    BountyClosed {
        bounty_id: [u8; 32],
        outcome: u8,
        winner: [u8; 32],
    },
    FeeTaken {
        subject: [u8; 32],
        fee: u128,
        /// A uint256 on chain, read as at most 64 bits.
        epoch: u64,
    },
    JuryOpened {
        jury_id: [u8; 32],
        subject_kind: u8,
        subject_id: [u8; 32],
        draw_block: u64,
    },
    JuryDrawn {
        jury_id: [u8; 32],
        jurors: [[u8; 32]; 5],
    },
    Verdict {
        jury_id: [u8; 32],
        outcome: u128,
        majority: u8,
    },
    JuryFailed {
        jury_id: [u8; 32],
    },
    VerdictFinal {
        jury_id: [u8; 32],
        outcome: u128,
        reversed: bool,
    },
    Registered {
        machine_id: [u8; 32],
        operator: [u8; 20],
        owner: [u8; 20],
        release: [u8; 32],
        amount: u128,
    },
    Slashed {
        machine_id: [u8; 32],
        reason: u8,
        prover: [u8; 20],
        amount: u128,
    },
    ExitRequested {
        machine_id: [u8; 32],
        withdrawable_at: u64,
    },
    BondChanged {
        machine_id: [u8; 32],
        bond: u128,
        locked: u128,
    },
    ProofPosted {
        bounty_id: [u8; 32],
        poster: [u8; 20],
        statement: [u8; 32],
        reward: u128,
        commit_end: u64,
        reveal_end: u64,
    },
    ProofWon {
        bounty_id: [u8; 32],
        machine_id: [u8; 32],
        proof_hash: [u8; 32],
    },
    ProofUnmet {
        bounty_id: [u8; 32],
        reason: u8,
    },
}
