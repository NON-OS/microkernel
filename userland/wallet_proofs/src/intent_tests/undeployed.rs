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

//! A call is built only for a contract deployed on the chain it goes to.

use nonos_nox_config::{Contract, MAINNET, SEPOLIA};

use super::kinds::every;
use crate::intent::{calldata, encode, to};

#[test]
fn nothing_is_built_for_a_contract_not_deployed() {
    let none = |_| None;
    assert_eq!(encode(&every()[0], none), None, "approve names its spender");
    for chain in [MAINNET, SEPOLIA] {
        for p in every().iter().filter(|p| p.kind() != 1) {
            assert_eq!(to(p, chain), None, "{p:?}");
        }
        assert_eq!(calldata(&every()[0], chain), None);
    }
    assert_eq!(
        to(&every()[0], 11155111),
        Some(nonos_nox_config::address(11155111, Contract::NoxToken).unwrap())
    );
    assert_eq!(to(&every()[1], 5), None, "an unknown chain");
}
