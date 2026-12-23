// NØNOS Operating System
// Copyright (C) 2026 NØNOS Contributors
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

//! A production loader is built with the device policy key of the release or
//! not at all, by the rule the build script includes.

include!("../../build_trust/policy_key.rs");

/// x and y of the P-256 key whose scalar is 32 bytes of 7.
const TEST_KEY: &str = "1e18532fd4754c02f3041d9c75ceb33b83ffd81ac7ce4fe882ccb1c98bc5896e\
                        a46c311c4e2ff40dd96a3653e6e45445d32dfe486eced75c7a90c6a18881c0a3";

/// A point of the curve with x = 0 written as x + p.
const X_PAST_P: &str = "ffffffff00000001000000000000000000000000ffffffffffffffffffffffff\
                        66485c780e2f83d72433bd5d84a06bb6541c2af31dae871728bf856a174f93f4";

fn bytes(hex: &str) -> Vec<u8> {
    let byte = |i| u8::from_str_radix(&hex[i..i + 2], 16).unwrap();
    (0..128).step_by(2).map(byte).collect()
}

fn test_key() -> Vec<u8> {
    bytes(TEST_KEY)
}

#[test]
fn a_key_that_is_no_point_of_the_curve_is_refused_in_every_build() {
    let mut keys = vec![vec![1; 64], vec![0xFF; 64], bytes(X_PAST_P)];
    for at in [0, 31, 32, 63] {
        let mut key = test_key();
        key[at] ^= 1;
        keys.push(key);
    }
    for key in keys {
        for production in [false, true] {
            assert!(device_policy_key(Some(key.clone()), production).is_err(), "{key:x?}");
        }
    }
}

#[test]
fn the_release_key_of_the_repository_is_a_point_of_the_curve() {
    let key = include_bytes!("../../../nonos-data/trust/policy/device_policy_p256.pub");
    assert!(on_p256(key));
}

#[test]
fn a_production_build_needs_a_key() {
    assert!(device_policy_key(None, true).is_err());
    assert!(device_policy_key(Some(vec![0; 64]), true).is_err());
    assert_eq!(device_policy_key(Some(test_key()), true), Ok(test_key()));
}

#[test]
fn any_other_build_without_a_key_carries_zeros() {
    assert_eq!(device_policy_key(None, false), Ok(vec![0; 64]));
}

#[test]
fn a_key_of_another_length_is_refused_in_every_build() {
    for production in [false, true] {
        for len in [0, 63, 65] {
            assert!(device_policy_key(Some(vec![1; len]), production).is_err(), "{len}");
        }
    }
}
