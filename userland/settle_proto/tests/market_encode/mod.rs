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

//! Each market record written back as its log, from the events'
//! declarations in nox/vyper/src, or the Solidity reference for the proof
//! bounty (indexed fields as topics, the rest as words), apart from the
//! readers, so a field read from the wrong place does not come back.

use nonos_settle_proto::market::*;

fn n(v: u128) -> [u8; 32] {
    let mut w = [0; 32];
    w[16..].copy_from_slice(&v.to_be_bytes());
    w
}

fn a(v: [u8; 20]) -> [u8; 32] {
    let mut w = [0; 32];
    w[12..].copy_from_slice(&v);
    w
}

fn log(topics: &[[u8; 32]], words: &[[u8; 32]]) -> (Vec<[u8; 32]>, Vec<u8>) {
    (topics.to_vec(), words.concat())
}

pub fn encode(r: &Record) -> (Vec<[u8; 32]>, Vec<u8>) {
    use Record::*;
    match *r {
        Listed { listing_id, machine_id, kind, price_model, price, payout } => log(
            &[LISTED_TOPIC, listing_id, machine_id],
            &[n(kind.into()), n(price_model.into()), n(price), a(payout)],
        ),
        Delisted { listing_id } => log(&[DELISTED_TOPIC, listing_id], &[]),
        OrderClosed { order_id, outcome } => {
            log(&[ORDER_CLOSED_TOPIC, order_id], &[n(outcome.into())])
        }
        BountyPosted { bounty_id, poster, reward, claim_end, reveal_end } => log(
            &[BOUNTY_POSTED_TOPIC, bounty_id, a(poster)],
            &[n(reward), n(claim_end.into()), n(reveal_end.into())],
        ),
        BountyClosed { bounty_id, outcome, winner } => {
            log(&[BOUNTY_CLOSED_TOPIC, bounty_id], &[n(outcome.into()), winner])
        }
        FeeTaken { subject, fee, epoch } => {
            log(&[FEE_TAKEN_TOPIC, subject], &[n(fee), n(epoch.into())])
        }
        JuryOpened { jury_id, subject_kind, subject_id, draw_block } => log(
            &[JURY_OPENED_TOPIC, jury_id, subject_id],
            &[n(subject_kind.into()), n(draw_block.into())],
        ),
        JuryDrawn { jury_id, jurors } => log(&[JURY_DRAWN_TOPIC, jury_id], &jurors),
        Verdict { jury_id, outcome, majority } => {
            log(&[VERDICT_TOPIC, jury_id], &[n(outcome), n(majority.into())])
        }
        JuryFailed { jury_id } => log(&[JURY_FAILED_TOPIC, jury_id], &[]),
        VerdictFinal { jury_id, outcome, reversed } => {
            log(&[VERDICT_FINAL_TOPIC, jury_id], &[n(outcome), n(reversed.into())])
        }
        Registered { machine_id, operator, owner, release, amount } => {
            log(&[REGISTERED_TOPIC, machine_id, a(operator), a(owner)], &[release, n(amount)])
        }
        Slashed { machine_id, reason, prover, amount } => {
            log(&[SLASHED_TOPIC, machine_id, a(prover)], &[n(reason.into()), n(amount)])
        }
        ExitRequested { machine_id, withdrawable_at } => {
            log(&[EXIT_REQUESTED_TOPIC, machine_id], &[n(withdrawable_at.into())])
        }
        BondChanged { machine_id, bond, locked } => {
            log(&[BOND_CHANGED_TOPIC, machine_id], &[n(bond), n(locked)])
        }
        ProofPosted { bounty_id, poster, statement, reward, commit_end, reveal_end } => log(
            &[PROOF_POSTED_TOPIC, bounty_id, a(poster)],
            &[statement, n(reward), n(commit_end.into()), n(reveal_end.into())],
        ),
        ProofWon { bounty_id, machine_id, proof_hash } => {
            log(&[PROOF_WON_TOPIC, bounty_id, machine_id], &[proof_hash])
        }
        ProofUnmet { bounty_id, reason } => {
            log(&[PROOF_UNMET_TOPIC, bounty_id], &[n(reason.into())])
        }
    }
}
