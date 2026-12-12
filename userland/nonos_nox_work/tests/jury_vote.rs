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

//! The vote of a juror and its salt: bits by claim, nothing when a claim
//! cannot be judged, and a salt the machine finds again from its secret
//! that differs by secret, panel, machine and round.

mod host;

use host::Host;
use nonos_marketplace_abi::Keccak;
use nonos_nox_work::jury_calls::vote_commit;
use nonos_nox_work::jury_vote::{claims_vote, vote_salt, MAX_CLAIMS, SALT_TAG};

const S: [u8; 32] = [0x5e; 32];
const J: [u8; 32] = [0x77; 32];
const M: [u8; 32] = [0x44; 32];

#[test]
fn a_vote_is_one_bit_a_passing_claim() {
    assert_eq!(claims_vote(&[Some(true)]), Some(1));
    assert_eq!(claims_vote(&[Some(false)]), Some(0));
    assert_eq!(claims_vote(&[Some(false), Some(true), Some(true)]), Some(0b110));
    assert_eq!(claims_vote(&[Some(true); MAX_CLAIMS]), Some(0xff));
    assert_eq!(claims_vote(&[]), None);
    assert_eq!(claims_vote(&[Some(true); MAX_CLAIMS + 1]), None);
    assert_eq!(claims_vote(&[Some(true), None, Some(true)]), None, "cannot judge: no commit");
}

#[test]
fn the_salt_is_found_again_and_differs_where_it_must() {
    let base = vote_salt(&Host, &S, &J, &M, 0);
    assert_eq!(base, vote_salt(&Host, &S, &J, &M, 0));
    let mut words = Host.keccak256(SALT_TAG).to_vec();
    for w in [S, J, M, [0; 32]] {
        words.extend_from_slice(&w);
    }
    assert_eq!(base, Host.keccak256(&words));
    let others = [
        vote_salt(&Host, &[0x5f; 32], &J, &M, 0),
        vote_salt(&Host, &S, &[0x78; 32], &M, 0),
        vote_salt(&Host, &S, &J, &[0x45; 32], 0),
        vote_salt(&Host, &S, &J, &M, 1),
    ];
    for o in others {
        assert_ne!(o, base);
    }
    let round0 = vote_commit(&Host, &J, &M, 1, &base);
    assert_ne!(round0, vote_commit(&Host, &J, &M, 1, &others[3]), "a redraw hides the vote");
}
