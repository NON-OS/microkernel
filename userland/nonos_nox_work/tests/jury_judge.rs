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

//! The vote of a juror on a sealed-tests bounty: claim bits from the run,
//! bit 7 alone for what the poster owes, a clear bit for what a claimant
//! owes, and no vote for what the juror cannot do.

mod host;

use host::Host;
use nonos_hash::sha256;
use nonos_nox_work::jury_judge::{judge, Bounty, Claim, Judged, Runner, Seal, SEAL_FAILED};
use nonos_nox_work::vault::seal_vault;

const ID: [u8; 32] = [0xb0; 32];
const KEY: [u8; 32] = [0x6b; 32];
const ARCHIVE: &[u8] = b"pass: an even length; hang: no answer";

/// Passes an even length; "hang" never ends; only ARCHIVE holds tests.
struct Even;

impl Runner for Even {
    fn tests_ok(&self, archive: &[u8]) -> bool {
        archive == ARCHIVE
    }

    fn run(&self, archive: &[u8], solution: &[u8]) -> Option<bool> {
        assert_eq!(archive, ARCHIVE, "the run gets the opened archive");
        (solution != b"hang").then_some(solution.len().is_multiple_of(2))
    }
}

fn claim(s: &[u8]) -> Claim<'_> {
    Claim { proof_hash: Some(sha256(s)), solution: Some(s) }
}

fn run(seal: Seal, ct: Option<&[u8]>, claims: &[Claim<'_>], late: bool) -> Judged {
    let v = seal_vault(&Host, &ID, &KEY, ARCHIVE).unwrap();
    let b = Bounty { id: ID, vault_commit: v.commit, vault: ct.map(|c| (v.hash, c)) };
    judge(&Host, &b, seal, claims, &Even, late)
}

fn ct() -> Vec<u8> {
    seal_vault(&Host, &ID, &KEY, ARCHIVE).unwrap().ciphertext
}

#[test]
fn bit_i_is_claim_i_passing_the_tests() {
    let (c, k) = (ct(), Seal::Key(KEY));
    let none = Claim { proof_hash: None, solution: Some(b"ab") };
    let all = [claim(b"ab"), claim(b"abc"), none, claim(b"abcd")];
    assert_eq!(run(k, Some(&c), &all, false), Judged::Vote(0b1001), "not revealed: clear");
    assert_eq!(run(k, Some(&c), &[claim(b"a"); 7], true), Judged::Vote(0));
    assert_eq!(run(k, Some(&c), &[claim(b"ab"); 7], true), Judged::Vote(0x7f));
}

#[test]
fn a_solution_not_its_proof_hash_fails() {
    let c = ct();
    let other = Claim { proof_hash: Some(sha256(b"cd")), solution: Some(b"ab") };
    assert_eq!(run(Seal::Key(KEY), Some(&c), &[other, claim(b"ab")], false), Judged::Vote(0b10));
}

#[test]
fn a_missing_solution_waits_then_fails() {
    let c = ct();
    let late = Claim { proof_hash: Some(sha256(b"ab")), solution: None };
    let claims = [claim(b"ab"), late];
    assert_eq!(run(Seal::Key(KEY), Some(&c), &claims, false), Judged::Wait);
    assert_eq!(run(Seal::Key(KEY), Some(&c), &claims, true), Judged::Vote(0b01));
    let unrevealed = [claim(b"ab"), Claim { proof_hash: None, solution: None }];
    assert_eq!(run(Seal::Key(KEY), Some(&c), &unrevealed, false), Judged::Vote(0b01), "owes none");
}

#[test]
fn what_the_poster_owes_waits_then_is_bit_seven_alone() {
    let (c, one) = (ct(), [claim(b"ab")]);
    for late in [false, true] {
        let owed = if late { Judged::Vote(SEAL_FAILED) } else { Judged::Wait };
        assert_eq!(run(Seal::NotYet, Some(&c), &one, late), owed, "no seal");
        assert_eq!(run(Seal::Key(KEY), None, &one, late), owed, "no vault");
        assert_eq!(run(Seal::Failed, Some(&c), &one, late), Judged::Vote(SEAL_FAILED));
    }
    assert_eq!(SEAL_FAILED, 0x80);
}

#[test]
fn a_vault_not_as_committed_or_without_tests_is_bit_seven() {
    let mut bad = ct();
    bad[0] ^= 1;
    let one = [claim(b"ab")];
    assert_eq!(run(Seal::Key(KEY), Some(&bad), &one, false), Judged::Vote(SEAL_FAILED));
    assert_eq!(run(Seal::Key([0x6c; 32]), Some(&ct()), &one, false), Judged::Vote(SEAL_FAILED));
    let v = seal_vault(&Host, &ID, &KEY, ARCHIVE).unwrap();
    let wrong =
        Bounty { id: [0xb1; 32], vault_commit: v.commit, vault: Some((v.hash, &v.ciphertext)) };
    assert_eq!(judge(&Host, &wrong, Seal::Key(KEY), &one, &Even, false), Judged::Vote(SEAL_FAILED));
    let junk = seal_vault(&Host, &ID, &KEY, b"no tests").unwrap();
    let b =
        Bounty { id: ID, vault_commit: junk.commit, vault: Some((junk.hash, &junk.ciphertext)) };
    assert_eq!(judge(&Host, &b, Seal::Key(KEY), &one, &Even, true), Judged::Vote(SEAL_FAILED));
}

#[test]
fn what_the_juror_cannot_do_is_no_vote() {
    let c = ct();
    let k = Seal::Key(KEY);
    assert_eq!(run(Seal::NoKey, Some(&c), &[claim(b"ab")], true), Judged::Abstain);
    assert_eq!(run(k, Some(&c), &[claim(b"ab"), claim(b"hang")], true), Judged::Abstain);
    assert_eq!(run(k, Some(&c), &[], true), Judged::Abstain);
    assert_eq!(run(k, Some(&c), &[claim(b"ab"); 8], true), Judged::Abstain, "bit 7 is reserved");
}
