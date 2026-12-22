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
//! Naming the machine's audio when it cannot play.
//! Management frame protection in the choice: any AKM that protects them
//! runs BIP-CMAC-128 or is refused, and PSK-SHA256 is taken only where the
//! access point can protect them, at the level it asks for.

use crate::rsn_tests::body;
use nonos_wifi_core::rsn::{parse_rsne, select, JoinPolicy, Pmf, SelectError};
use nonos_wifi_core::wpa::akm::Akm;

const CAPABLE: u16 = 0x0080;
const REQUIRED: u16 = 0x00C0;

/// An RSNE whose group management cipher is suite `bip` of 00-0F-AC.
fn with_bip(akms: &[u8], caps: u16, bip: u8) -> Vec<u8> {
    let mut b = body(4, &[4], akms, caps);
    b.extend_from_slice(&[0, 0, 0x00, 0x0f, 0xac, bip]);
    b
}

#[test]
fn a_protected_join_with_any_bip_but_cmac_128_is_refused() {
    for (akm, akms, caps) in
        [(Akm::Sae, [8], CAPABLE), (Akm::PskSha256, [6], CAPABLE), (Akm::Psk, [2], REQUIRED)]
    {
        let gmac = parse_rsne(&with_bip(&akms, caps, 12)).unwrap();
        assert_eq!(select(&gmac, false, JoinPolicy::ANY), Err(SelectError::BadProtection));
        let cmac = parse_rsne(&with_bip(&akms, caps, 6)).unwrap();
        assert_eq!(select(&cmac, false, JoinPolicy::ANY).unwrap().akm, akm);
    }
}

#[test]
fn psk_sha256_is_taken_only_with_protection_and_at_its_level() {
    for (caps, pmf) in [(CAPABLE, Pmf::Capable), (REQUIRED, Pmf::Required)] {
        let ap = parse_rsne(&body(4, &[4], &[6], caps)).unwrap();
        let s = select(&ap, false, JoinPolicy::ANY).unwrap();
        assert_eq!((s.akm, s.pmf), (Akm::PskSha256, pmf), "{caps:#06x}");
    }
    let alone = parse_rsne(&body(4, &[4], &[6], 0)).unwrap();
    assert_eq!(select(&alone, false, JoinPolicy::ANY), Err(SelectError::UnsupportedAkm));
    let beside_psk = parse_rsne(&body(4, &[4], &[2, 6], 0)).unwrap();
    let s = select(&beside_psk, false, JoinPolicy::ANY).unwrap();
    assert_eq!((s.akm, s.pmf), (Akm::Psk, Pmf::Off));
}
