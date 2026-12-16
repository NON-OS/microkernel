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

//! The views settle reads from two RPC hosts, pinned by what they are, and
//! the rule that the two must say the same bytes.

use nonos_nox_config::Contract;
use nonos_settle_proto::{agreed, two_hosts, view, EIO, EPROTO, TWO_HOSTS};

#[test]
fn the_views_one_lying_host_could_turn_into_a_loss() {
    let named: Vec<(Contract, &str)> =
        TWO_HOSTS.iter().map(|id| view(*id).map(|v| (v.contract, v.signature)).unwrap()).collect();
    assert_eq!(
        named,
        vec![
            (Contract::Escrow, "orderOf(bytes32)"),
            (Contract::Escrow, "credit(address)"),
            (Contract::ReleaseRegistry, "reproduced(bytes32,bytes32)"),
            (Contract::ReleaseRegistry, "claimOf(bytes32)"),
        ]
    );
    assert!(TWO_HOSTS.iter().all(|id| two_hosts(*id)));
    assert!(!two_hosts(21) && !two_hosts(10) && !two_hosts(0), "one host for the rest");
}

#[test]
fn two_hosts_agree_only_byte_for_byte() {
    let word = [7u8; 64].to_vec();
    assert_eq!(agreed(&word, std::slice::from_ref(&word)), Ok(()));
    let mut other = word.clone();
    other[63] ^= 1;
    assert_eq!(agreed(&word, &[other]), Err(EIO), "one bit off");
    assert_eq!(agreed(&word, &[word[..32].to_vec()]), Err(EIO), "a prefix");
    assert_eq!(agreed(&word, &[]), Err(EPROTO), "no answer");
    assert_eq!(agreed(&word, &[word.clone(), word.clone()]), Err(EPROTO), "two answers");
}
