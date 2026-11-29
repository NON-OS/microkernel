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

//! Ed25519 key blinding, held to Tor's test_blinding_basics vector.

use crate::crypto::keccak::sha3_256_parts;
use crate::hex;

const BASEPOINT: &[u8] = b"(15112221349535400772501151409588531511454012693041857206046113283949847762202, 46316835694926478169428394003475163141307993866256225615783033603165251855960)";

/// Tor's blinding vector: identity 833990B0..., time period 1234, length
/// 1440 minutes.
#[test]
fn blinding_matches_tor() {
    let public: [u8; 32] =
        hex("833990B085C1A688C1D4C8B1F6B56AFAF5A2ECA674449E1D704F83765CCB7BC6").try_into().unwrap();
    let mut nonce = b"key-blind".to_vec();
    nonce.extend_from_slice(&1234u64.to_be_bytes());
    nonce.extend_from_slice(&1440u64.to_be_bytes());
    let param = sha3_256_parts(&[b"Derive temporary signing key\0", &public, BASEPOINT, &nonce]);
    assert_eq!(
        param.to_vec(),
        hex("379E50DB31FEE6775ABD0AF6FB7C371E060308F4F847DB09FE4CFE13AF602287")
    );

    let blinded = nonos_ed25519::blind_public(&public, &param).expect("on the curve");
    assert_eq!(
        blinded.to_vec(),
        hex("3A50BF210E8F9EE955AE0014F7A6917FB65EBF098A86305ABB508D1A7291B6D5")
    );

    let credential = sha3_256_parts(&[b"credential", &public]);
    let subcredential = sha3_256_parts(&[b"subcredential", &credential, &blinded]);
    assert_eq!(
        subcredential.to_vec(),
        hex("635D55907816E8D76398A675A50B1C2F3E36B42A5CA77BA3A0441285161AE07D")
    );
}

#[test]
fn a_key_off_the_curve_is_refused() {
    let mut bad = [0u8; 32];
    bad[0] = 2;
    assert!(nonos_ed25519::blind_public(&bad, &[1u8; 32]).is_none());
}
